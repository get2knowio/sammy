# Classic Outlook adapter: verification record

**Feature**: `specs/008-windows-mail-search` (prompt SP-008) | **Date**: 2026-12-26 (UTC) |
**Branch**: `008-windows-mail-search`, from `a194101` (version 0.4.0). The results below are of commit
`78c6150`, the first commit of that branch.

Implemented and run by AI coding agents in a Linux container. No person has run anything on a
Windows host. All data is synthetic; no inbox, account or credential was used.

## Outcome

**The classic Outlook provider is built and tested against a stand-in. Native support for classic
Outlook is unverified**: no step was run against Outlook. **The served path is unsupported on
Windows (issue #48), so no agent can reach Outlook through Sammy on any platform.**

- **Passed**: on Linux x86_64, format, clippy, the tests of the root workspace and of
  `experiments/mcp`, the 1.85 check, and clippy, which only type-checks, for
  `x86_64-pc-windows-msvc` and `aarch64-apple-darwin` (708 tests passed, 1 ignored, and 29; see "Commands run").
- **Not yet run**: every CI leg. The Windows-only code (the system transport, its stand-in harness
  HW01 to HW08, the runner rows TR09 to TR12 and TR14) has never run on Windows.
- **Missing for the prompt's pass criterion**: every native observation. No search of a real
  Outlook mailbox, no security prompt, no refusal, no proof that reading a table leaves messages
  unread, no check that any object-model term the script uses exists, and no check that Windows
  PowerShell 5.1 can reach Outlook this way.
- **Next decisions**, the maintainer's: keep PowerShell as the route to COM, or authorize a native
  binding with `unsafe` code or a dependency (#79); and leave the served path unsupported on
  Windows until #48 is settled, which means this provider is one no agent can reach yet.

## Labels

- **observed**: a command was run and its result seen (platform named), or a named CI run.
- **documented**: stated by a named source (`specs/008-windows-mail-search/research.md`,
  "Sources"). Those pages were retrieved when the design was written and were not read again
  here.
- **inferred**: concluded from sources or from the code.
- **untested** / **unverified**: not seen by anyone.
- **not observed**: a native checklist row nobody has yet carried out.

Nothing about Outlook, its object model, the Object Model Guard, new Outlook or how Windows
PowerShell reaches COM is `observed` here. A result on Linux says nothing about Windows; a result
on a Windows CI leg says nothing about Outlook.

## Hosts

| Host | What it is | Used for |
| --- | --- | --- |
| Linux container | Linux 6.18.44, x86_64; rustc 1.101.0, and 1.85.1 for the minimum | everything observed here |
| CI runners | `Lint (fmt + clippy)`, `Minimum Rust (1.85)`, six `Test (...)` jobs | "Per platform": all passed in run 52000955560 |
| Windows host with classic Outlook | **no Windows host with Outlook** | nothing |

## Prerequisites

| Prerequisite | State found |
| --- | --- |
| Spec 002, the mail contract (decision 02, `fixtures/mail/`) | Present; Outlook's coverage there is `open` and `unverified` |
| Spec 005, the served path | Present on Linux and macOS; **missing on Windows** (#48) |
| Spec 007, the adapter shape and the contract suite | Present; natively unverified (`docs/verification/macos.md`) |
| Spec 010, the release-claims suite | Present |
| A Windows host with classic Outlook and a prepared, synthetic profile | **Missing.** Done instead, in the prompt's words: build, run mock tests, give exact remaining steps, and mark native support unverified |

## What was built

| What | Where |
| --- | --- |
| The provider: profile, scope, parser, normalization, matching, ordering, identifiers, outcome mapping | `crates/sammy-mail-outlook/` (depends on `sammy-core` alone) |
| The one script | `crates/sammy-mail-outlook/src/script.rs` |
| The one process start of the crate | `crates/sammy-mail-outlook/src/transport/runner.rs`; the program, options and environment in `transport/system.rs` (Windows only) |
| Selection: `sammy serve --outlook <profile>` in place of `--store` or `--apple-mail` | `src/cli.rs`, `src/provider.rs`, `src/main.rs`, `src/diag.rs` |
| The shared contract suite, with one hook for binding values | `tests/support/provider_contract.rs`, `tests/provider_contract.rs` |
| Stand-in and provider rows | `tests/support/outlook_stand_in.rs`, `tests/outlook_provider.rs`, `tests/outlook_executable.rs`, `tests/outlook_tools.rs` |
| Comparison tool for a prepared Windows host | `examples/outlook_native_check.rs` |
| Read-only helpers, run by a person, never by Sammy | `docs/verification/outlook-identifiers.ps1`, `docs/verification/outlook-snapshot.ps1` |

## How Outlook is reached

`C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe`, a constant path, started with six
arguments: `-NoLogo`, `-NoProfile`, `-NonInteractive`, `-Sta`, `-Command`, the script's text.
Nothing follows the script. The environment is cleared and then holds six variables:
`SystemRoot=C:\Windows`, `windir=C:\Windows`, `SystemDrive=C:`, `SAMMY_OUTLOOK_PROFILE`,
`SAMMY_OUTLOOK_STORE` and `SAMMY_OUTLOOK_FOLDER`. The last three are hexadecimal digits: the
owner's profile name, the binding's store fingerprint and the binding's folder identifier.
Nothing of the request is passed. The working directory is `C:\Windows`, standard input is
closed, standard error is discarded unread, standard output is read to a bound of 48 MiB, and the
deadline is 30 seconds. No execution-policy option is passed.

The script, in full (entry, a line feed, body; row PS14 holds this text to the code and to the
contract):

```powershell
function Classic { return [System.Diagnostics.Process]::GetProcessesByName('OUTLOOK').Length }
function Modern { return [System.Diagnostics.Process]::GetProcessesByName('olk').Length }
function Locate { return [System.Runtime.InteropServices.Marshal]::GetActiveObject('Outlook.Application') }
$ErrorActionPreference = 'Stop'
$inv = [System.Globalization.CultureInfo]::InvariantCulture
$lf = [System.String][System.Char]10
function Hex($text) {
  $out = [System.Text.StringBuilder]::new()
  foreach ($unit in $text.ToCharArray()) {
    $null = $out.Append(([System.Int32]$unit).ToString('x4', $inv))
  }
  return $out.ToString()
}
function Field($value, $most) {
  if ($null -eq $value) { return '-' }
  $text = [System.String]$value
  if ($text.Length -gt $most) { $text = $text.Substring(0, $most) }
  if ($text.Length -eq 0) { return '=' }
  return (Hex $text)
}
function Digest($text) {
  $sha = [System.Security.Cryptography.SHA256CryptoServiceProvider]::new()
  $bytes = $sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes([System.String]$text))
  $out = [System.Text.StringBuilder]::new()
  foreach ($byte in $bytes) {
    $null = $out.Append($byte.ToString('x2', $inv))
  }
  return $out.ToString()
}
function Answer($rest) { return 'sammy-outlook 1' + $lf + $rest + $lf + 'end' }
function Main {
  try {
    $wantProfile = $env:SAMMY_OUTLOOK_PROFILE
    $wantStore = $env:SAMMY_OUTLOOK_STORE
    $wantFolder = $env:SAMMY_OUTLOOK_FOLDER
    if ($null -eq $wantProfile -or $null -eq $wantStore -or $null -eq $wantFolder) { return (Answer 'error internal') }
    if ((Classic) -eq 0) {
      if ((Modern) -gt 0) { return (Answer 'error new-outlook') }
      return (Answer 'error not-running')
    }
    $app = $null
    try { $app = Locate } catch { return (Answer 'error not-reachable') }
    if ($null -eq $app) { return (Answer 'error not-reachable') }
    $session = $app.Session
    if ((Hex ([System.String]$session.CurrentProfileName)) -cne $wantProfile) { return (Answer 'error profile-mismatch') }
    $found = 0
    $storeId = $null
    foreach ($store in $session.Stores) {
      $id = [System.String]$store.StoreID
      if ((Digest $id) -ceq $wantStore) {
        $found = $found + 1
        $storeId = $id
      }
    }
    if ($found -eq 0) { return (Answer 'error store-missing') }
    if ($found -gt 1) { return (Answer 'error store-ambiguous') }
    $folder = $null
    try { $folder = $session.GetFolderFromID($wantFolder, $storeId) } catch { return (Answer 'error folder-missing') }
    if ($null -eq $folder) { return (Answer 'error folder-missing') }
    if (([System.String]$folder.EntryID) -cne $wantFolder) { return (Answer 'error folder-missing') }
    if (([System.String]$folder.StoreID) -cne $storeId) { return (Answer 'error folder-missing') }
    $table = $folder.GetTable('', 0)
    $columns = $table.Columns
    $null = $columns.RemoveAll()
    $null = $columns.Add('EntryID')
    $null = $columns.Add('http://schemas.microsoft.com/mapi/proptag/0x0E060040')
    $null = $columns.Add('http://schemas.microsoft.com/mapi/proptag/0x0037001F')
    $null = $columns.Add('http://schemas.microsoft.com/mapi/proptag/0x0C1A001F')
    $null = $columns.Add('http://schemas.microsoft.com/mapi/proptag/0x0C1E001F')
    $null = $columns.Add('http://schemas.microsoft.com/mapi/proptag/0x0C1F001F')
    $count = $table.GetRowCount()
    if ($count -gt 5000) { return (Answer 'error too-many') }
    $out = [System.Text.StringBuilder]::new()
    $seen = 0
    while (-not $table.EndOfTable) {
      $values = $table.GetNextRow().GetValues()
      $seen = $seen + 1
      if ($seen -gt $count) { return (Answer 'error changed') }
      if ($values.Length -ne 6) { return (Answer 'error internal') }
      $id = [System.String]$values[0]
      $when = $values[1]
      if ($id.Length -eq 0 -or $id.Length -gt 512) { return (Answer 'error internal') }
      if ($when -isnot [System.DateTime]) { return (Answer 'error internal') }
      $ms = [System.Int64][System.Math]::Floor(([System.Decimal]($when.Ticks - 621355968000000000)) / 10000)
      $null = $out.Append($lf).Append((Hex $id)).Append(' ').Append($ms.ToString($inv)).Append(' ').Append((Field ($values[2]) 512)).Append(' ').Append((Field ($values[3]) 512)).Append(' ').Append((Field ($values[4]) 16)).Append(' ').Append((Field ($values[5]) 640))
    }
    if ($seen -ne $count) { return (Answer 'error changed') }
    if ($table.GetRowCount() -ne $count) { return (Answer 'error changed') }
    return (Answer ('ok ' + $count.ToString($inv) + $out.ToString()))
  } catch {
    $e = $_.Exception
    while ($null -ne $e.InnerException) { $e = $e.InnerException }
    return (Answer ('error hresult ' + ([System.Int32]$e.HResult).ToString($inv)))
  }
}
function Emit($text) {
  $bytes = [System.Text.Encoding]::ASCII.GetBytes([System.String]$text)
  $stream = [System.Console]::OpenStandardOutput()
  $stream.Write($bytes, 0, $bytes.Length)
  $stream.Flush()
}
Emit (Main)
```

| About | Documented | Inferred | Unverified |
| --- | --- | --- | --- |
| Transport (R1) | what `-Command`, `-NoProfile`, `-NonInteractive`, `-Sta` do; a command string is not a script file, so `Restricted` execution policy permits it | that this reaches the running Outlook as an ordinary COM client | that the standard library's quoting delivers the multi-line script intact; that the path exists on every supported Windows, ARM64 included; that no console window appears |
| Environment (R2) | none | that nothing of the launching environment reaches the helper (the runner clears it; observed on Linux with `/usr/bin/env`, TR05) | that PowerShell and COM work without any per-user variable |
| Values (R3) | that arguments after `-Command` become code | that an environment value is not parsed as code; hexadecimal text cannot be more than digits | none beyond the above |
| Terms (R6) | the object-model members, by name (VBA documentation) | that new Outlook runs as `olk.exe` | every MAPI property tag; how PowerShell presents a COM date, a missing value and an entry identifier; that reading a table leaves `UnRead` alone; that `GetActiveObject` never starts Outlook |

**Observed, on PowerShell 7.4.6 on Linux, which is not Windows PowerShell 5.1.** In a throwaway
copy of the tree, with the program path, directory and `-Sta` option replaced (`-Sta` is not
supported off Windows), the harness rows HW01 to HW08 and the no-application-named check passed
(10 tests), with the thread culture set to `fa-IR` in HW08. The exact product script, run by that
PowerShell, printed the answer `error not-running` and nothing on standard error. Both helper
scripts ran: unchanged, they said Outlook is not running and did nothing; with the attach call
replaced by a stand-in they printed the documented lines, and the store fingerprint equalled the
one the product's `Digest` produces. This shows the PowerShell language logic only. The real tree
was not changed for it. It is not a Windows observation.

## The script host

| Aspect | What is known | Native row |
| --- | --- | --- |
| Execution policy | documented: applies to script files; a command string is not one. Sammy never passes `-ExecutionPolicy` | NW01, NW04 |
| Language mode | documented: under AppLocker or Application Control, ConstrainedLanguage mode forbids the COM and .NET calls. Inferred: the helper then fails, and the expected answer is `provider_failure`. Sammy never tries to leave that mode (#85) | NW01, NW24 |
| Security software | untested: it may block or log a long PowerShell command | NW24 |
| Bitness | inferred: Outlook is out of process, so a 64-bit or ARM64 helper works with a 32-bit or 64-bit Outlook | NW21 |
| Apartment | documented: `-Sta` is the default since 3.0 and is given explicitly | NW21 |
| Window | untested: whether a console window appears when the service has no console | NW24 |

## Commands run and their results

All observed on the Linux container, 2026-12-26.

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | clean |
| `cargo clippy --all-targets --all-features --locked -- -D warnings` | clean (clippy 1.101.0) |
| `cargo test --all-features --locked` | 54 test binaries, 708 passed, 0 failed, 1 ignored |
| `cargo test --release --locked --test release_claims` | 91 passed, 0 failed |
| `cargo build --release --locked`, `cargo build --examples --locked` | succeeded |
| `strings target/release/sammy \| grep -ci powershell` | 0: the Linux build holds no path to PowerShell |
| `cargo +1.85 check --workspace --all-targets --locked` | succeeded |
| `cargo clippy --keep-going --all-targets --all-features --locked --target x86_64-pc-windows-msvc -- -D warnings` | clean. **Type-check only; nothing ran.** An earlier run failed on a constant in `tests/outlook_executable.rs` that only the Unix test used; fixed |
| the same for `aarch64-apple-darwin` | clean (type-check only) |
| fmt, clippy and test with `--manifest-path experiments/mcp/Cargo.toml` | clean; 29 passed. The prototype depends on nothing this feature changes |
| `git diff --exit-code main -- crates/sammy-core crates/sammy-mail-memory crates/sammy-mail-apple .github CHANGELOG.md docs/decisions` | no difference |
| `git diff main -- Cargo.toml Cargo.lock` | one new member, one new path dependency, one new path package; no registry package |
| `sh docs/verification/readiness.sh <dir>` | exit 0, every step 0 (see "Release claims") |

A second AI agent then reviewed the tree adversarially and changed tests, comments and documents,
not the script or any product behaviour. It planted 22 dangerous edits in a scratch copy (18 in
the script, 4 in the runner's options, program and environment); a rule other than the text
comparison caught each. Two needed a stricter lexer: a member reached by a computed name, and dot
sourcing. The option list, which nothing held off Windows, is now held whole. The longest harness
command is 15,122 characters. The harness passed again under PowerShell 7 on Linux (above, "How Outlook is reached").

The quickstart's Windows-GNU type check was replaced by the MSVC one above, the target CI uses.
The quickstart's §4 (the service by hand) was not run by hand: X41 and X42 run it.

Test counts per binary, from the run cited under "Release claims" (root, then `experiments/mcp`):

| Test binary | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| `src/lib.rs` (sammy) | 15 | 0 | 0 |
| `src/main.rs` (sammy) | 0 | 0 | 0 |
| `tests/apple_mail_executable.rs` (apple_mail_executable) | 2 | 0 | 0 |
| `tests/apple_mail_provider.rs` (apple_mail_provider) | 22 | 0 | 0 |
| `tests/approvals.rs` (approvals) | 25 | 0 | 0 |
| `tests/approvals_executable.rs` (approvals_executable) | 13 | 0 | 0 |
| `tests/audit_log.rs` (audit_log) | 15 | 0 | 0 |
| `tests/bodies_file.rs` (bodies_file) | 2 | 0 | 0 |
| `tests/executable.rs` (executable) | 15 | 0 | 0 |
| `tests/independence.rs` (independence) | 12 | 0 | 0 |
| `tests/mail_contract.rs` (mail_contract) | 13 | 0 | 0 |
| `tests/mail_eml.rs` (mail_eml) | 3 | 0 | 1 |
| `tests/mcp_privacy.rs` (mcp_privacy) | 2 | 0 | 0 |
| `tests/mcp_protocol.rs` (mcp_protocol) | 22 | 0 | 0 |
| `tests/mcp_schema.rs` (mcp_schema) | 4 | 0 | 0 |
| `tests/mcp_session.rs` (mcp_session) | 35 | 0 | 0 |
| `tests/memory_provider.rs` (memory_provider) | 14 | 0 | 0 |
| `tests/outlook_executable.rs` (outlook_executable) | 2 | 0 | 0 |
| `tests/outlook_provider.rs` (outlook_provider) | 30 | 0 | 0 |
| `tests/outlook_tools.rs` (outlook_tools) | 3 | 0 | 0 |
| `tests/owner_console.rs` (owner_console) | 14 | 0 | 0 |
| `tests/policy_file.rs` (policy_file) | 7 | 0 | 0 |
| `tests/policy_fixture_conformance.rs` (policy_fixture_conformance) | 1 | 0 | 0 |
| `tests/policy_identity.rs` (policy_identity) | 4 | 0 | 0 |
| `tests/policy_matrix.rs` (policy_matrix) | 10 | 0 | 0 |
| `tests/policy_revisions.rs` (policy_revisions) | 2 | 0 | 0 |
| `tests/provider_contract.rs` (provider_contract) | 70 | 0 | 0 |
| `tests/read_contract.rs` (read_contract) | 3 | 0 | 0 |
| `tests/read_session.rs` (read_session) | 19 | 0 | 0 |
| `tests/release_claims.rs` (release_claims) | 91 | 0 | 0 |
| `tests/revocation.rs` (revocation) | 15 | 0 | 0 |
| `tests/store_file.rs` (store_file) | 8 | 0 | 0 |
| `tests/workspace_layout.rs` (workspace_layout) | 3 | 0 | 0 |
| `src/lib.rs` (sammy_core) | 14 | 0 | 0 |
| `tests/dispatch.rs` (dispatch) | 5 | 0 | 0 |
| `tests/grants.rs` (grants) | 31 | 0 | 0 |
| `tests/independence.rs` (independence) | 4 | 0 | 0 |
| `tests/redaction.rs` (redaction) | 1 | 0 | 0 |
| `src/lib.rs` (sammy_mail_apple) | 28 | 0 | 0 |
| `tests/independence.rs` (independence) | 5 | 0 | 0 |
| `tests/script.rs` (script) | 11 | 0 | 0 |
| `src/lib.rs` (sammy_mail_memory) | 2 | 0 | 0 |
| `tests/independence.rs` (independence) | 2 | 0 | 0 |
| `src/lib.rs` (sammy_mail_outlook) | 28 | 0 | 0 |
| `tests/independence.rs` (independence) | 6 | 0 | 0 |
| `tests/script.rs` (script) | 16 | 0 | 0 |
| doc tests, sammy | 0 | 0 | 0 |
| doc tests, sammy_core | 27 | 0 | 0 |
| doc tests, sammy_core | 26 | 0 | 0 |
| doc tests, sammy_mail_apple | 1 | 0 | 0 |
| doc tests, sammy_mail_apple | 1 | 0 | 0 |
| doc tests, sammy_mail_memory | 2 | 0 | 0 |
| doc tests, sammy_mail_outlook | 1 | 0 | 0 |
| doc tests, sammy_mail_outlook | 1 | 0 | 0 |
| `src/main.rs` (sammy_mcp_mock) | 4 | 0 | 0 |
| `src/bin/sdk_echo.rs` (sdk_echo) | 0 | 0 | 0 |
| `tests/conformance.rs` (conformance) | 1 | 0 | 0 |
| `tests/enforcement.rs` (enforcement) | 12 | 0 | 0 |
| `tests/privacy.rs` (privacy) | 3 | 0 | 0 |
| `tests/sdk_echo.rs` (sdk_echo) | 1 | 0 | 0 |
| `tests/transcript.rs` (transcript) | 3 | 0 | 0 |
| `src/lib.rs` (sammy_mcp_probe) | 2 | 0 | 0 |
| `src/main.rs` (sammy_mcp_probe) | 0 | 0 | 0 |
| `tests/independence.rs` (independence) | 2 | 0 | 0 |
| `tests/sammy_local.rs` (sammy_local) | 1 | 0 | 0 |
| doc tests, sammy_mcp_probe | 0 | 0 | 0 |

## Row results

"observed" means the test passed on the Linux container; "not yet run" rows point at "Per
platform".

| Rows | Where | State on Linux |
| --- | --- | --- |
| P00 to P14 (the shared contract, Outlook with ascending and with descending identifiers; memory and Apple Mail unchanged) | `tests/provider_contract.rs` | observed |
| O01 to O20, O23 to O35 and J10 (stand-in) | `tests/outlook_provider.rs` and unit tests of the crate | observed |
| O21, O22 (answer grammar, duplicates) | unit tests of the crate | observed |
| PS01 to PS17 (the script's text) | `crates/sammy-mail-outlook/tests/script.rs` and unit tests | observed |
| TR01 to TR08, TR13 (the bounded runner; off Windows) | unit tests of the crate | observed |
| TR09 to TR12, TR14 (Windows) | unit tests of the crate | passed on both Windows CI legs ("Per platform") |
| HW01 to HW08 (the script under the system's PowerShell against a stand-in) | `transport/system.rs`, Windows only | passed on both Windows CI legs; a stand-in, not Outlook |
| CL05 to CL08 (command line) | `src/cli.rs` | observed |
| X41 to X44 (executable) | `tests/outlook_executable.rs` | observed |
| X45 (not Unix) | same | passed on both Windows CI legs |
| E03 (the comparison tool builds and lints) | `examples/outlook_native_check.rs` | observed |
| E04 (the tool off Windows, by hand) | same | observed: `cases` with synthetic values printed 23 case lines, "11 of 23 match" and status 69 (the 12 cases that reach the provider answered `unsupported`; 9 `invalid_request` and 2 `denied` cases matched); `once` and `ids` printed `unsupported`, status 69; wrong arguments, the usage line, status 64 |
| E05 (the helper scripts' text) | `tests/outlook_tools.rs` | observed |
| D15 to D21 (structure) | `tests/independence.rs`, `tests/workspace_layout.rs`, the crate's `tests/independence.rs` | observed |
| VO01, VO08, VO09, VO13 (release claims) | `tests/release_claims.rs` | observed. VO10 passed on both Windows CI legs; VO11 is a re-run of other tests; VO12 is a decision |

## Breakages

Each was made, the named tests were seen to fail on Linux, and the change was reverted.

| | Breakage made | Seen to fail |
| --- | --- | --- |
| BW1 | the search text put into a value handed to the transport | O02, O03, O04, O07, O27, O28, O32 |
| BW2 | the store taken from the request's alias | O02 to O32 and every `outlook_*` contract row, P05 among them |
| BW3 | the shape check of the binding skipped | O07 |
| BW4 | `store-ambiguous` treated as `ok 0` | O12, O29, O35 (and PS14, run before this record existed) |
| BW5 | `profile-mismatch` mapped to `provider_failure` | O11, O29, O35 |
| BW6 | `new-outlook` mapped to `unavailable` | O09, O29, O35 |
| BW7 | `hresult -2147221246` mapped to `provider_failure` | O16, O29 |
| BW8 | milliseconds rounded instead of cut | O23 |
| BW9 | the limit applied before filtering | the Outlook rows P01, P02, P03, P06, P08, P11, P14 |
| BW10 | the native identifier used as the message identifier | O27, O28 |
| BW11 | an answer without `end` accepted | O21 |
| BW12 | the address returned whatever its type | O24 |
| BW13 | `$folder.Items` added to the script | PS04, PS11, PS12, PS14 |
| BW14 | the empty filter replaced with `$wantFolder` | PS10, PS13, PS14 |
| BW15 | the lock removed | O31 |
| BW16 | `OutlookHost` reporting search supported everywhere | X41 |
| BW17 | the profile printed in the unsupported line | X41, X44 |
| VO08 | the unsupported line reworded | VO08's test (`vo08_vo09_classic_outlook_is_unsupported_and_asks_no_provider`) |

## Per platform

From [run 52000955560](https://github.com/get2knowio/sammy/actions/runs/52000955560) on `48dd483` (pull request 87); `48dd483` is the cited commit plus two test-only changes: the list of variables Windows adds in TR11, and the wording of two assertion messages. macOS aarch64 is from the run's second attempt: the first was cancelled before any step ran. Every job passed. Test counts are root tests + `experiments/mcp`; each leg has 1 ignored test, the fixture writer.

The first run of the branch, on `073586f`, failed on Windows aarch64 alone: TR11 found `PROCESSOR_ARCHITECTURE` in the child's environment, which Windows on ARM64 adds itself. The runner had passed only the two variables given; the test's list of variables the system adds was extended. No product code changed.

| | Lint | 1.85 | Linux x86_64 | Linux aarch64 | macOS aarch64 | macOS x86_64 | Windows x86_64 | Windows aarch64 | experiments |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| clippy | pass | not run there | pass | pass | pass | pass | pass | pass | pass (in each leg) |
| tests (count) | not run there | not run there | 708 + 29 | 708 + 29 | 704 + 29 | 704 + 29 | 591 + 29 | 591 + 29 | 29 on each leg |
| release build | not run there | `cargo check` passes | pass | pass | pass | pass | pass | pass | not built there |
| TR01 to TR14, HW01 to HW08, X41 to X45 that ran | | | TR01 to TR08, TR13; X41 to X44 | TR01 to TR08, TR13; X41 to X44 | TR01 to TR08, TR13; X41 to X44 | TR01 to TR08, TR13; X41 to X44 | TR04, TR09 to TR12, TR14; HW01 to HW08; X45 | TR04, TR09 to TR12, TR14; HW01 to HW08; X45 | |

## What the Windows legs will and will not show

They will compile and lint the Windows-only code, run the stand-in tests, test the bounded runner
with system programs, and run the script's logic under the system's PowerShell against a
PowerShell stand-in. They do not start, address or script Outlook, and will show nothing about the
object model's terms, scope, the guard, identifiers, dates, sender fields or read state. X45 will
show that `serve` is unsupported there. If the hosted runners cannot run the harness, HW01 fails
with that stated and the rows are recorded as not observed; they are not removed.

## What the host reports, and the Object Model Guard

Documented: there is no per-application grant. Under default settings with healthy antivirus,
cross-process callers run without a security warning, so by default nothing asks the owner. A
warning that does appear names no program reliably, and "allow access for" a period allows every
caller of the object model, not this one. Only `Columns.Add` among the script's terms is
protected. Sammy never answers, dismisses or avoids a prompt and changes no setting. The host
therefore reports the OS permission as granted and a refusal is found at dispatch and answered
`permission_required` (the error number mapped for that is unverified). A prompt nobody answers
runs against the 30 second deadline and gives `unavailable`; what then happens to the prompt is
untested. Rows NW04, NW05 and NW23 observe these.

## The served path

**Unsupported on Windows** (issue #48): `sammy serve`, with any source, prints
`sammy: unsupported on this platform` and exits 69 there. So no agent can reach Outlook through
Sammy on any platform, and no release may claim classic Outlook. Off Windows, `serve --outlook`
says `sammy: outlook unsupported on this platform`, serves, and answers `unsupported`. The
comparison tool does not need the served path: it goes through `Engine` and the provider.

## The native checklist

No step was done in this run, no step is done by CI, and **every row is "not observed"**.

### 1. Preconditions. Do not start unless all hold

1. A Windows host you may use for this, with classic Outlook installed, signed in to a Windows
   user account made for this test and for nothing else. Sammy and Outlook run as that same user,
   neither elevated.
2. An Outlook profile made for this test, named `sammy-test`, that holds **only** the ten
   synthetic messages of `fixtures/mail/store.json`, in two stores created for the test and
   arranged as the fixture says: one store with a folder for the personal inbox and a folder
   `Archive`, one store with a folder for the work inbox. No personal account, no real mailbox,
   no real credential. The profile must not be connected to any real mail service that holds
   other mail.
3. The host's security settings are as its administrator left them. You change **none** for this
   test: not Trust Center's Programmatic Access, not the antivirus, not PowerShell's execution
   policy, not any registry value.
4. The repository at the commit under test, built on that host: `cargo build --locked` and
   `cargo build --examples --locked`.
5. You have read steps NW01 to NW27 and the stop conditions.

Loading the messages (issue #19, unsettled). **Untested.** The suggested method: two new Outlook
Data Files (`.pst`) added to the `sammy-test` profile, with the files under `fixtures/mail/eml/`
dragged into their folders. Outlook may record the import time as the received time, and may
treat a dragged file as an attachment or a draft rather than a received message; a row without a
delivery time makes the provider answer `provider_failure` (provider contract §3.2), which is
then the finding. A local synthetic IMAP server, as spec 007 suggests for Apple Mail, is the
alternative and gives an IMAP store rather than a data file. Record which you used and what kind
of store resulted.

If the received times Outlook shows differ from the fixture's, do not edit the fixture. Record
the times Outlook shows, work out the expected order from them by decision 02 §5, and record that
the expectation was adjusted (decision 02 §14).

### 2. Stop conditions

Stop, close Outlook, and record what happened, if:

- a message that is not one of the ten appears in any output or in Outlook;
- any step would require a real account or credential, or a changed security setting;
- the comparison tool prints `non-fixture message`;
- the snapshot after differs from the snapshot before (finish recording, then stop);
- Outlook or Windows shows a prompt or a window you did not expect while a step runs. Read it,
  record its exact wording and the program it names, and answer it yourself as the step says.
  **Nothing in Sammy, and no tool of this checklist, may answer it for you.**
- NW02 finds a term that is absent or differs.

Never run a step against a profile that holds personal mail.

### 3. Steps

For every step record: the date, the host's model and processor, and the output or what you saw.
Do not paste message text other than fixture text. `<check>` stands for
`cargo run --locked --example outlook_native_check --`.

| Row | Step | Command or action | Record | State |
| --- | --- | --- | --- | --- |
| NW01 | Versions and settings, read and not changed | `winver`; Outlook ▸ File ▸ Office Account ▸ About Outlook (version, build, 32- or 64-bit); in a PowerShell window `$PSVersionTable.PSVersion`, `$ExecutionContext.SessionState.LanguageMode`, `Get-ExecutionPolicy -List`; `dir C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe`; Outlook ▸ File ▸ Options ▸ Trust Center ▸ Trust Center Settings ▸ Programmatic Access (which option is selected, and the antivirus status it shows); `cargo --version`; `git rev-parse HEAD` | Each value. Whether Windows is on `C:` | not observed |
| NW02 | The object-model terms | Outlook ▸ Alt+F11 ▸ F2 (Object Browser), library Outlook | For each term of outlook-provider.md §3.3 rule 4 (`Session`, `CurrentProfileName`, `Stores`, `StoreID`, `GetFolderFromID`, `EntryID`, `GetTable`, `Columns`, `RemoveAll`, `Add`, `GetRowCount`, `EndOfTable`, `GetNextRow`, `GetValues`): present or absent, and its signature. The value of `olUserItems`. If a term is absent or differs, **stop**: the script must be corrected and reviewed first | not observed |
| NW03 | The identifiers to bind | Open `docs/verification/outlook-identifiers.ps1`, read it, and paste its text into a PowerShell window (do not change the execution policy to run it as a file) | The profile name; per store its fingerprint and the length of its `StoreID`; per folder its `EntryID` and that identifier's length. **Whether any `StoreID` is longer than 256 characters** (the reason a fingerprint is bound) and whether every folder `EntryID` is at most 256. Any prompt this step raised: it is PowerShell's, not Sammy's; record its wording | not observed |
| NW04 | The first search, and any security prompt | With Outlook running in `sammy-test`: `<check> once sammy-test <personal-fingerprint> <inbox-id>` | Whether a prompt appeared. If so: its exact wording, **which program it names**, its buttons, how long you took, what you chose, and the tool's line. If you take longer than 30 seconds the expected line is `unavailable`; record whether the prompt was still on screen afterwards and what answering it then did. If no prompt: the tool's line (expected `returned 5 message(s)`) | not observed |
| NW05 | The guard refuses | Only if NW04 showed a prompt: repeat and choose **Deny** | The line. Expected `permission_required`. If it is `provider_failure`, the error number differs from the one mapped; note that for a corrected mapping. If NW04 showed no prompt: record "not observable under this host's settings", and do **not** change a setting to make it observable | not observed |
| NW06 | Outlook not running | Close Outlook; confirm in Task Manager that no `OUTLOOK.EXE` remains. Run the NW04 command. Look at the taskbar and Task Manager | The line (expected `unavailable`) and **whether Outlook started** (expected: it did not) | not observed |
| NW07 | New Outlook only | Only on a host where new Outlook is installed: with classic Outlook closed and new Outlook open, run the NW04 command. If the host has no classic Outlook at all, say so | The line (expected `unsupported`); whether a process named `olk.exe` is what Task Manager shows for new Outlook; whether anything started. On a host without new Outlook: "not applicable on this host" | not observed |
| NW08 | A missing store | `<check> once sammy-test 0000000000000000000000000000000000000000000000000000000000000000 <inbox-id>` | Expected `unknown_mailbox` | not observed |
| NW09 | Stores that share a name | Before NW11, give the two test data files the same display name (Data File Properties), or note that they already share one. The result is read from NW14 | That each alias returned only its own store's messages. Whether NW03 lists two different fingerprints for them (expected yes) | not observed |
| NW10 | A profile switch | Close Outlook. Start it with another, empty test profile (`outlook.exe /profile <other>`). Run the NW04 command. Then return to `sammy-test` and run it again | First line expected `unavailable`; second expected `returned 5 message(s)` | not observed |
| NW11 | Snapshot before | Paste `docs/verification/outlook-snapshot.ps1` into a PowerShell window after reading it; save its output as `before.txt` | The file: per folder its count and unread count; per message its folder, identifier and read state | not observed |
| NW12 | A wrong folder identifier | `<check> once sammy-test <personal-fingerprint> <work-inbox-id>` (a folder of the other store) | Expected `unknown_mailbox` | not observed |
| NW13 | Snapshot after, and the comparison | After NW14: the snapshot again as `after.txt`; `fc before.txt after.txt` | The comparison. Expected: no difference. Any difference is a mutation and a failed row. Also: Outlook's own unread counts in the folder pane, by eye | not observed |
| NW14 | Every recorded case | `<check> cases sammy-test <personal-fingerprint> <personal-inbox-id> <work-fingerprint> <work-inbox-id>` | The whole output: one line per case with expected labels, returned labels and `match` or `differ`; the final count. Expected: every case `match`, with the tied pair in either order as decision 02 §7 allows | not observed |
| NW15 | Headers against the fixture | From NW14's detail lines | Any field that differs, by label and field name. `p-receipt-01` has no sender name in the fixture: what did Outlook give? | not observed |
| NW16 | Received-time precision and zone, and sender fields | From NW15, and Outlook's own display of two messages. Set the host's time zone to one other than UTC before NW14 if you may | Whether the returned times equal the fixture's UTC seconds, and the host's zone. For each store kind present: the address type Outlook reports for a sender (`SMTP`, `EX`, other) and whether an address was returned (issue #20) | not observed |
| NW17 | Long and non-ASCII subjects | Optional, synthetic only: add to the test folder one message whose subject is 300 ASCII characters and one whose subject is 200 characters of a non-ASCII script, both containing the word `receipt` near the end; `<check> once ...` | Whether each was returned (the tool prints a count only), from which the truncation rule of the table follows: by characters or by bytes (issue #18). Remove both afterwards and repeat NW11 | not observed |
| NW18 | Time taken | `Measure-Command` around the NW04 command, three times | Seconds per search, which include PowerShell's start-up. Do not use a real folder to measure a large one | not observed |
| NW19 | Identifier stability | `<check> ids sammy-test <personal-fingerprint> <inbox-id>`, then again. Then restart Outlook and repeat NW03 | Same within a run (expected yes); across runs (expected no). Whether the store fingerprint and folder `EntryID` are the same after Outlook restarts, and after the host restarts (expected yes; if not, a binding cannot be kept and that is the finding) | not observed |
| NW20 | What else the object model allows | From NW02's Object Browser: list the members a program in Sammy's position could call without a prompt on this host (sending, deleting, bodies, other stores). **Do not exercise any** | The list. It is the size of what the fixed script withholds | not observed |
| NW21 | The helper's environment, bitness and privileges | From NW01: Outlook's bitness and the host's architecture. While NW14 runs, Task Manager's Details tab: the `powershell.exe` row's architecture and whether it is elevated. Then, if you may: start Outlook elevated ("Run as administrator") and run the NW04 command from an ordinary window | That the search works across the bitness found. The line with Outlook elevated (expected `unavailable`) | not observed |
| NW22 | Outlook exits normally afterwards | After NW14, close Outlook by its window | Whether `OUTLOOK.EXE` leaves Task Manager within a minute; whether any `powershell.exe` started by the tool remains | not observed |
| NW23 | A deadline | Only if NW04 showed a prompt: run the NW04 command and leave the prompt unanswered for 40 seconds | The line (expected `unavailable` at about 30 seconds); that no `powershell.exe` remains; the state of the prompt | not observed |
| NW24 | Security software and windows | During NW04 and NW14 | Whether a console window flashed; whether antivirus or another product showed a warning, blocked `powershell.exe`, or logged an event (Windows Security ▸ Protection history). If blocked: the tool's line (expected `provider_failure` or `unavailable`) | not observed |
| NW25 | A search folder | If the test store has a search folder (for example "Unread Mail"): take its `EntryID` from NW03's listing, if listed, and run `<check> once ...` with it | The line. Decision 02 §12 wants `unknown_mailbox`; record what is given (issue #21) | not observed |
| NW26 | The served path | `target\debug\sammy.exe serve --endpoint s --policy p --outlook sammy-test --device d --audit a` | Expected: `sammy: unsupported on this platform`, exit status 69 (`echo %ERRORLEVEL%`), no file created (issue #48). Nothing more can be checked through the service on Windows | not observed |
| NW27 | Clean-up | Remove the two data files from the profile and delete them, or keep the profile for the next run; delete `before.txt` and `after.txt` | What was left in place | not observed |

### 4. The policy for these steps

The comparison tool does not read a policy file: it builds its policy from the fingerprints and
folder identifiers on its command line. A policy file for the owner's own later use is the
repository's `fixtures/policy/example-owner-policy.json` with its `account` and `mailbox` values
replaced by a fingerprint and folder identifier that NW03 printed, saved outside the repository.

### 5. What the comparison tool prints

`examples/outlook_native_check.rs`. It contacts Outlook only through `Engine` and
`OutlookProvider<SystemTransport>`, so every query it makes is one the product would make. It
does not use the service's endpoint.

| Mode | Arguments | Output |
| --- | --- | --- |
| `cases` | `<profile> <personal-fingerprint> <personal-inbox-id> <work-fingerprint> <work-inbox-id>` | Per case of `fixtures/mail/cases.json`: `case <name>: expected <labels or code>; returned <labels or code>; match\|differ`, followed, for each fixture message returned for the first time, by `<label>: sender-name ok\|differs, sender-address ok\|differs, subject ok, received ok\|differs`. Last line: `<n> of 23 match`. Exit 0 only if all match, else 1 |
| `once` | `<profile> <fingerprint> <folder-id>` | One search for `receipt` with limit 5 under a policy that binds one alias to the two values given: `returned <n> message(s)` or the error code (exit 1). No labels are printed |
| `ids` | `<profile> <fingerprint> <folder-id>` | The same search twice with one provider: `stable within run: yes\|no` |

The recorded cases bind the two inboxes only (the `all-bound` policy), so no other folder's
identifier is needed. The two cases that name an unbound alias are
denied by the policy core before any provider: `returned denied` counts as a match for their
recorded `unknown_mailbox`. Where the tied pair is expected, `cases` first makes one extra search
to learn the order of this run's identifiers (decision 02 §7). Wrong arguments print a usage line
(status 64).

A returned message whose subject is not a fixture subject ends the run at once with
`non-fixture message: stopping` and status 2; its text is not printed. On a platform other than
Windows every call that the core allows is answered `unsupported`, and the tool exits 69.

### 6. The two helper scripts

Both are under `docs/verification/`, are never compiled into or run by Sammy, have never been
run, and are checked only by reading and by row E05. Each attaches to the running Outlook as the
product's script does and never starts it.

| File | Prints | Reads |
| --- | --- | --- |
| `outlook-identifiers.ps1` | `profile <name>`; per store `store <fingerprint> <length of StoreID> <display name>`; per folder under it, to a depth of three, `folder <EntryID> <length> <folder path>` | `CurrentProfileName`, `Stores`, `StoreID`, `DisplayName`, `GetRootFolder`, `Folders`, `EntryID`, `FolderPath` |
| `outlook-snapshot.ps1` | per folder `folder <EntryID> items <n> unread <n>`; per message `item <folder EntryID> <item EntryID> unread <0\|1>` | the same, and `Items.Count`, `UnReadItemCount`, and through a table of each folder the columns `EntryID` and `UnRead` |

They use terms the product's script is forbidden (`Folders`, `GetRootFolder`, `DisplayName`,
`UnRead`): that is why they are separate, run by a person, on a profile that holds only synthetic
mail. Neither assigns to anything in Outlook, opens an item, or reads a subject, sender or body.

### 7. Recording

Each row filled in becomes: the state `observed`, the date, the host line (model, Windows version
and build, Outlook version, build and bitness, store kinds), the commit, and the result in a
sentence. A row whose result differs from the expectation stays in the table as observed, with
what happened; it is not rewritten to fit. The outcome line of the record changes from
"unverified" only when NW01 to NW16 and NW22 are observed and NW06, NW08, NW10, NW12, NW13 and
NW14 gave their expected results; otherwise it says which did not. NW05, NW07 and NW23 may be
"not observable on this host"; the outcome then says that the refusal path, new Outlook or the
deadline remain unobserved.

## Scope and its limits

- **What is enforced by Sammy**: the script is a constant, held by a test to an allow-list of read
  terms; the values handed over are the owner's profile and the authorized binding's two, all
  hexadecimal; one profile, one store and one folder are matched exactly or nothing is read; no
  item object is created; filtering, ordering and the limit are applied in Rust; the answer is
  parsed strictly; one call at a time, with a deadline and a bound.
- **What is not**: the object model a program in this position can use is far wider than the
  script (sending, deleting, bodies, other stores; NW20). The allow-list is reviewed text, not a
  sandbox, and PowerShell is a general interpreter.
- The profile is compared exactly, the store by the SHA-256 fingerprint of its `StoreID`, the folder
  by its `EntryID` text. If Outlook gives a second identifier text for the same folder, the
  comparison refuses it (fails closed).
- A folder over 5,000 rows is `unsupported` (#81).
- Table text is cut at 255 by Outlook; if that is by bytes, a long non-ASCII subject comes back
  shorter than the contract requires (#18, NW17).
- A folder whose `EntryID` is longer than 256 characters cannot be bound (the policy core's bound);
  the owner has no command that lists identifiers, only the helper script (#82).
- A bound search folder would aggregate folders of its store and nothing detects it (#21, NW25).
- Message identifiers last only for one run of the service (#17).
- One call to Outlook at a time, so queued calls can each wait the whole deadline (#53). If the
  service ends during a search, nothing ends the helper's deadline (#72).
- The Windows location is fixed as `C:\Windows`: a Windows installed elsewhere is answered
  `unavailable` (#80).
- `mail.read` is `unsupported` (#84).

## Requirements

"Passing rows" means observed on Linux only.

| Requirement | Shown by | State |
| --- | --- | --- |
| FR-001 | the deliverables check of tasks.md (Phase 9) | by the record or tasks named |
| FR-002 | D15, D16, D21; O01; quickstart.md §1 (`git diff` of the core is empty) | passing rows on Linux |
| FR-003 | O05, O06, PS11, PS12, X42 | passing rows on Linux |
| FR-004 | P05, P07, O14, PS12, PS13, HW02; NW09, NW11 | passing rows on Linux; Windows-only rows pass on both Windows CI legs; NW rows not observed |
| FR-005 | O11 to O15, HW05; NW08 to NW10 | passing rows on Linux; Windows-only rows pass on both Windows CI legs; NW rows not observed |
| FR-006 | O11, O15, HW05 | passing rows on Linux; Windows-only rows pass on both Windows CI legs |
| FR-007 | P01, P03, P06, P08, P10, P14; PS11, PS13 | passing rows on Linux |
| FR-008 | P11, O23 to O26; NW14 to NW17 | passing rows on Linux; NW rows not observed |
| FR-009 | P04, P12, O27, O28; NW19 | passing rows on Linux; NW rows not observed |
| FR-010 | PS01, PS14, PS15, D17 | passing rows on Linux |
| FR-011 | O02, O03, O04, O07, HW03 | passing rows on Linux; Windows-only rows pass on both Windows CI legs |
| FR-012 | PS01 to PS17 | passing rows on Linux |
| FR-013 | TR01 to TR12, HW01, HW08, D17; NW21 | passing rows on Linux; Windows-only rows pass on both Windows CI legs; NW rows not observed |
| FR-014 | O08, O09, PS11, HW05; NW06, NW07 | passing rows on Linux; Windows-only rows pass on both Windows CI legs; NW rows not observed |
| FR-015 | PS11, O16, O18; NW04, NW05 | passing rows on Linux; NW rows not observed |
| FR-016 | D17, D20 | passing rows on Linux |
| FR-017 | O19, HW05 | passing rows on Linux; Windows-only rows pass on both Windows CI legs |
| FR-018 | O31, TR02, TR03, TR10, TR12; NW22 | passing rows on Linux; Windows-only rows pass on both Windows CI legs; NW rows not observed |
| FR-019 | the record, section "The script host" (verification-record.md §2); NW21, NW24 | by the record or tasks named; NW rows not observed |
| FR-020 | J6, J7; O08 to O20 | passing rows on Linux |
| FR-021 | O16; NW05 | passing rows on Linux; NW rows not observed |
| FR-022 | O08, O10, O11, O18; NW06, NW10 | passing rows on Linux; NW rows not observed |
| FR-023 | O12, O13, O15; NW08, NW09 | passing rows on Linux; NW rows not observed |
| FR-024 | O20, O21, O22 | passing rows on Linux |
| FR-025 | O09, O33, TR13, X41 | passing rows on Linux |
| FR-026 | O35, HW06; outlook-provider.md §6 | passing rows on Linux; Windows-only rows pass on both Windows CI legs |
| FR-027 | O29, J10, X44 | passing rows on Linux |
| FR-028 | O18, TR02, TR10 | passing rows on Linux; Windows-only rows pass on both Windows CI legs |
| FR-029 | O21 | passing rows on Linux |
| FR-030 | CL05 to CL08, X43 | passing rows on Linux |
| FR-031 | CL06; §12; the unchanged tests of specs 005 to 007 | passing rows on Linux |
| FR-032 | O02; D18 | passing rows on Linux |
| FR-033 | X44, O29 | passing rows on Linux |
| FR-034 | X41, X42; VO08, VO09 | passing rows on Linux |
| FR-035 | X45; VO10 | passing rows on both Windows CI legs |
| FR-036 | D17, D18 | passing rows on Linux |
| FR-037 | O30 | passing rows on Linux |
| FR-038 | the record (verification-record.md §2, "What the host reports", "The served path") | by the record or tasks named |
| FR-040 | P00, P01 to P14 | passing rows on Linux |
| FR-041 | O01 to O35 | passing rows on Linux |
| FR-042 | HW01 to HW08, TR09 to TR12, J8 | passing rows on both Windows CI legs |
| FR-043 | §12 | by the record or tasks named |
| FR-050 | the record (verification-record.md); native-checklist.md | by the record or tasks named |
| FR-051 | the record (verification-record.md); native-checklist.md | by the record or tasks named |
| FR-052 | the record (verification-record.md); native-checklist.md | by the record or tasks named |
| FR-053 | the record (verification-record.md); native-checklist.md | by the record or tasks named |
| FR-054 | E03, E04; NW14 | passing rows on Linux; NW rows not observed |
| FR-055 | E05; NW03, NW11, NW13 (the helpers are checked by reading and by E05; they are never run by a test) | passing rows on Linux; NW rows not observed |
| FR-056 | BW1 to BW17 | each breakage seen to fail, then reverted |
| FR-057 | tasks.md, final phase | by the record or tasks named |
| FR-058 | tasks.md, the issues phase | by the record or tasks named |
| FR-059 | VO01, VO08 to VO13; §12 | passing rows on Linux for VO01, VO08, VO09, VO11 and VO13; VO10 passes on both Windows CI legs; VO12 is a decision |

## Tests and contracts of earlier specs that changed

| File | Change |
| --- | --- |
| `tests/support/provider_contract.rs` | a `binding` hook with an identity default (P00); the suite builds its policies through it. No row changed |
| `tests/support/mod.rs` | helpers that build an engine for bindings other than the literal names |
| `tests/provider_contract.rs` | two instantiations added |
| `tests/independence.rs` | six dependency names; the "named only in" rule covers `sammy_mail_outlook`; D20 added |
| `tests/workspace_layout.rs` | one assertion added (D19) |
| `src/diag.rs`, `src/cli.rs` unit tests | the new usage line and diagnostic; three-source alternative; no line removed |
| `tests/executable.rs`, `tests/apple_mail_executable.rs`, `tests/readiness/expect.rs` | the usage line or fragment they quote |
| `tests/readiness/service.rs` | `Config::Ol` |
| `tests/release_claims.rs` | VO01 three sources; VO08, VO09 and the `AM`-off-macOS assertions also run in `OL` on every Unix (the shared bodies were factored out, unchanged in what they assert); `serve --outlook` added to VP07 (VO10); VO13 recorded. **VC05** lists one more locked package, `sammy-mail-outlook`, and allows a second file that may start a program, the crate's `runner.rs` (the design omitted this; the suite failed until it was added); it now also holds the two program paths of the product to `osascript`'s and PowerShell's |
| `specs/010-release-verification/contracts/scenario-matrix.md`, `verdict-rules.md` | configuration `OL`; VO01 to VO13; VC05's wording; OL moves from rule 3 to rule 4 |
| `docs/verification/readiness.md`, `readiness-transcript.txt` | regenerated from a run on the finished tree |

No test was weakened, skipped or removed. `crates/sammy-core`, `crates/sammy-mail-memory`,
`crates/sammy-mail-apple`, `.github/`, `CHANGELOG.md` and `docs/decisions/` are unchanged.

## Release claims

| Row | State after this feature |
| --- | --- |
| VO01 | pass: the usage line names `--store`, `--apple-mail` and `--outlook <profile>` |
| VO02 to VO05 | not observed (this record) |
| VO06 | unsupported on Windows (#48); not observed here |
| VO07 | documented (#15) |
| VO08, VO09 | pass on Linux x86_64 |
| VO10 | pass on both Windows CI legs (run 52000955560) |
| VO11 | the contract and stand-in tests pass; a re-run, not a native observation |
| VO12 | the maintainer's open decision (#79); no test records it |
| VO13 | `mail.read` is seen to answer `unsupported`; a real body read is not built (#84) |

`docs/verification/readiness.md` cites a run of `docs/verification/readiness.sh` on 2026-12-26 at
19:47:07Z on commit `78c6150` with a clean working tree: 91 suite tests, 708 root tests with 1 ignored, 29 prototype tests, 181 row
records, none other than `pass`. (VO11 and VO12 are no longer recorded by a test that does not run them.) Verdict for classic Outlook: **revise** (rule 4).

## Deviations from the design

- VC05 (spec 010) had to change: it fixes the list of locked packages and the one file that may
  start a program. The design did not list it.
- The non-Unicode `--outlook` value is tested through the executable, not as a unit test in
  `src/cli.rs`, which the root's structure rules do not allow to use platform modules.
- TR10 waits on a signal name of its own (`sammynever`); the matrix was corrected to match.
- The bounded runner's test-only diagnosis function is compiled under `cfg(test)` on every
  target, with a Unix test, so that D17's rule about `cfg(` holds.
- The contract suite's `example` policy goes through the same binding hook as the others.

## Skipped checks

- Every native row, NW01 to NW27: no Windows host, no Outlook, no prepared profile.
- HW01 to HW08, TR09 to TR12, TR14, X45: passed on both Windows CI legs ("Per platform").
- Windows PowerShell 5.1: never run. The helper scripts and the harness were only run under
  PowerShell 7 on Linux.
- Loading the fixture messages into Outlook data files: never tried (#19).
- The design asks for every test to be seen failing before its code. That was seen for some
  files, not all; the breakages above show the access-control checks can fail.

## Issues

Commented on: #14, #15, #17, #18, #19, #20, #21, #23, #48, #72. Opened: #79 (the transport),
#80 (the helper's fixed path and environment), #81 (large folders), #82 (listing fingerprints and
folder identifiers), #83 (host permission and the guard), #84 (`mail.read`), #85 (script
restrictions), #86 (two bounded runners). **#14, #15 and #48 stay open**; nothing was closed.

No deferral marker is left: this search, which excludes this record because it quotes the
pattern, printed nothing.

```bash
git grep --untracked -nE "TODO|FIXME|XXX|unimplemented!|todo!" -- \
  crates/sammy-mail-outlook src tests examples fixtures docs/verification ':!docs/verification/windows.md' ':!docs/verification/macos.md'
```

## The next decision

1. **Transport** (#79): keep PowerShell and one fixed script, or authorize a native COM binding.
2. **The Windows endpoint** (#48): until it exists, this provider cannot be reached.
3. **Who runs the native checklist**, on which Windows host and which synthetic profile. Until
   NW01 to NW16 and NW22 are observed, native support stays unverified.
