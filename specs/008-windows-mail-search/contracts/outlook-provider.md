# Contract: the classic Outlook provider

**Feature**: `specs/008-windows-mail-search` | **Research**: [R1 to R15](../research.md)

What the crate `sammy-mail-outlook` offers, what it sends to Windows PowerShell, what it accepts
back, and what it answers. **Nothing here has been run against Outlook or on Windows.** Every
Outlook term below is documented or unverified as research R6 lists; native step NW02 confirms or
corrects them before any native row is recorded, and a correction changes §3 and the lists of
§3.3 together, in one reviewed change. If the script as written here does not run under
PowerShell on the Windows CI legs (rows HW), the implementer corrects it within the rules of
§3.3, in this contract and the code together, and reports the change.

## 1. The crate

`crates/sammy-mail-outlook/`, package `sammy-mail-outlook`, depending on `sammy-core` by path and
on nothing else. No `[dev-dependencies]`, no `[target.*]` table, no build script.

| Item | Kind | Notes |
| --- | --- | --- |
| `OutlookProvider<T, I = ProcessKey>` | struct | `new(transport: T, ids: I, profile: Profile)`; `calls() -> u64` (times `search` was entered). Implements `sammy_core::MailProvider` for `T: Transport, I: IdSource`: `search` as §7; `read` and `preview` keep the trait's defaults (`Unsupported`). `Send + Sync` when `T` and `I` are. |
| `Profile` | struct | `Profile::parse(&str) -> Option<Profile>`: 1 to 256 characters, none a control character. No other constructor. Its `Debug` prints a placeholder. |
| `Transport` | trait | `fn run(&self, script: &FixedScript, target: &Target<'_>) -> Result<Vec<u8>, TransportError>` |
| `FixedScript` | struct | No public constructor. `FixedScript::search()` is the only value. `entry() -> &'static str`, `body() -> &'static str`, `text() -> String` (entry, a line feed, body). |
| `Target<'a>` | struct | `profile()`, `store()`, `folder()` return `&'a str` (the profile name; the binding's account and mailbox). `variables() -> [(&'static str, String); 3]` gives the three names of §2 with their values, the profile as hex text (§4). Built only by the provider, from its `Profile` and `Authorized::binding()`, and only after the shape check of §7 step 3. Its `Debug` prints a placeholder. |
| `TransportError` | enum | `Unsupported`, `NotStarted`, `TimedOut`, `TooLarge`. Holds no text. |
| `SystemTransport` | struct | `new()`; the real transport (§2). Exists on every target; off Windows `run` returns `Err(Unsupported)` and starts nothing. |
| `SUPPORTED` | `const bool` | `true` exactly when compiled for `target_os = "windows"`. It says nothing about Outlook, and nothing about whether the service can run there (it cannot: issue #48). |
| `IdSource` | trait | `fn digest(&self, store: &str, folder: &str, native: &str) -> u64` |
| `ProcessKey` | struct | `new()`: an `IdSource` keyed at random for this process (`std::hash::RandomState`). |
| `MAX_MESSAGES`, `MAX_ANSWER_BYTES`, `DEADLINE` | consts | §8 |

No type that can hold text from Outlook, a profile name, a binding or a caller derives `Debug` or
implements `Display` with that text. The crate shares no code with `sammy-mail-apple` (each
provider depends on the core alone); what is alike is written twice (research R5, NI-8).

## 2. The system transport (Windows only)

`src/transport/system.rs`, compiled only for `target_os = "windows"`, holds the program's path,
the argument list and the fixed environment. It calls the bounded runner of
`src/transport/runner.rs`, which knows nothing of Outlook and holds the crate's only
`Command::new`. The runner is compiled for Windows, and for every other target only in the
crate's own unit tests (`cfg(any(target_os = "windows", test))`); neither module is public, and
no public function runs a script other than `FixedScript::search()`.

| Aspect | Value |
| --- | --- |
| Program | `C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe`, a constant. Never looked up on a search path or through the environment. |
| Arguments, in order | `-NoLogo`, `-NoProfile`, `-NonInteractive`, `-Sta`, `-Command`, the script's text. Six arguments, always; nothing follows the script. Each is one process argument; no shell is involved. No `-ExecutionPolicy`, `-EncodedCommand`, `-File` or `-WindowStyle`. |
| Environment | Cleared, then exactly six variables: `SystemRoot=C:\Windows`, `windir=C:\Windows`, `SystemDrive=C:`, and `SAMMY_OUTLOOK_PROFILE`, `SAMMY_OUTLOOK_STORE`, `SAMMY_OUTLOOK_FOLDER` from `Target::variables()`. |
| Working directory | `C:\Windows` |
| Standard input | Closed (null). |
| Standard output | A pipe, read by one thread up to `MAX_ANSWER_BYTES` + 1. |
| Standard error | Discarded (null). Never read, logged or returned. |
| Deadline | `DEADLINE` from the start. On expiry the child is killed and reaped: `TimedOut`. |
| Over the bound | The child is killed and reaped: `TooLarge`. |
| Cannot be started | `NotStarted`. |
| Exit status | Not used. The answer is self-delimiting (§4). The child is always reaped. |
| Concurrency | The provider holds a lock for the whole call (§7), so at most one child exists. |

The three values are hexadecimal digits only (§7 step 3 and §4), so nothing in the environment
can be more than digits. Nothing a caller sent is among them.

**Unverified** (research R1, R2): that the standard library's quoting delivers the script's text
intact as one argument; that PowerShell starts with this environment; that nothing but the answer
is written to standard output; that this path exists on every supported Windows. Rows HW01 to
HW08 observe these on the Windows CI legs without Outlook; NW01 and NW21 observe them natively.
The pre-authorized correction, if PowerShell does not start with this environment, is research
R2's: further constants that depend on neither the user nor the caller, each recorded.

## 3. The fixed script

Windows PowerShell 5.1. ASCII. The text below is the product's, character for character (row
PS14).

### 3.1 Entry (the only text that names an application)

```powershell
function Classic { return [System.Diagnostics.Process]::GetProcessesByName('OUTLOOK').Length }
function Modern { return [System.Diagnostics.Process]::GetProcessesByName('olk').Length }
function Locate { return [System.Runtime.InteropServices.Marshal]::GetActiveObject('Outlook.Application') }
```

### 3.2 Body (never run against Outlook)

```powershell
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

What it does, in order: reads the three values; refuses if classic Outlook is not running;
attaches to it without starting it; requires the open profile to be the owner's; requires exactly
one store whose identifier has the bound fingerprint; resolves the folder by identifier in that
store and checks what came back; takes a table of that folder's visible items with the empty
filter; replaces its columns with six; refuses more than 5,000 rows; reads every row; checks the
count before and after; writes one answer as raw ASCII bytes. It creates no item object, sorts
and filters nothing, and names no window, key press, file, registry key, setting or other
program. The number `621355968000000000` is the count of 100-nanosecond ticks from year 1 to
1970.

### 3.3 Structure rules (enforced by rows PS01 to PS15 on every platform)

The test reads the text with a small lexer: single-quoted literals first, then bracketed types
and indexes, variables, `::` and `.` members, `-word` operators, numbers, punctuation and bare
words. Rules apply to tokens, not substrings.

1. The entry is exactly the three lines of §3.1. The body contains none of `Outlook`, `OUTLOOK`,
   `olk`, `GetActiveObject`, `GetProcessesByName`, `Marshal`, `Process`, `Diagnostics`,
   `InteropServices`.
2. Every bracketed type is one of: `System.String`, `System.Char`, `System.Int32`,
   `System.Int64`, `System.Decimal`, `System.Math`, `System.DateTime`,
   `System.Text.StringBuilder`, `System.Text.Encoding`,
   `System.Security.Cryptography.SHA256CryptoServiceProvider`, `System.Globalization.CultureInfo`,
   `System.Console`; and, in the entry alone, `System.Diagnostics.Process` and
   `System.Runtime.InteropServices.Marshal`. Every other bracket holds one of the digits `0` to
   `5` and follows `$values`.
3. Every static member (after `::`) is one of `new`, `InvariantCulture`, `UTF8`, `ASCII`,
   `Floor`, `OpenStandardOutput`; and, in the entry alone, `GetProcessesByName` and
   `GetActiveObject`.
4. Every instance member (after `.`) is one of the **Outlook terms** `Session`,
   `CurrentProfileName`, `Stores`, `StoreID`, `GetFolderFromID`, `EntryID`, `GetTable`,
   `Columns`, `RemoveAll`, `Add`, `GetRowCount`, `EndOfTable`, `GetNextRow`, `GetValues`, or one
   of the **language members** `Length`, `Substring`, `ToCharArray`, `ToString`, `Append`,
   `ComputeHash`, `GetBytes`, `Ticks`, `Write`, `Flush`, `Exception`, `InnerException`,
   `HResult`.
5. Nothing of Outlook is assigned to: every `=` outside a literal directly follows a variable
   name, and `+=`, `-=`, `++` and `--` do not occur. (PowerShell's comparisons are words, so
   every `=` is an assignment.) A `.` is always followed by a member's name: one before a
   variable or a parenthesis would reach a computed member or run a command.
6. None of these characters occurs outside a literal, and none of the first four inside one
   either: `"`, the backtick, `\`, `;`, then `|`, `&`, `<`, `>`, `%`, `?`, `@`, `#`, `~`, `!`,
   `^`, `*`. So there is no pipeline, call operator, redirection, alias character, here-string,
   comment, sub-expression in a string or line continuation.
7. Every bare word is one of the keywords `function`, `if`, `foreach`, `in`, `while`, `return`,
   `try`, `catch`, or one of the script's own functions `Classic`, `Modern`, `Locate`, `Hex`,
   `Field`, `Digest`, `Answer`, `Main`, `Emit`. No cmdlet, alias or program is named; no word
   contains a hyphen.
8. Every `-word` operator is one of `-eq`, `-ne`, `-gt`, `-ceq`, `-cne`, `-or`, `-not`, `-isnot`.
9. Every variable is `$null`, `$_`, `$ErrorActionPreference`, one of the three
   `$env:SAMMY_OUTLOOK_PROFILE`, `$env:SAMMY_OUTLOOK_STORE`, `$env:SAMMY_OUTLOOK_FOLDER`, or one
   of the script's own names (`$inv`, `$lf`, `$text`, `$out`, `$unit`, `$value`, `$most`, `$sha`,
   `$bytes`, `$byte`, `$rest`, `$wantProfile`, `$wantStore`, `$wantFolder`, `$app`, `$session`,
   `$found`, `$storeId`, `$store`, `$id`, `$folder`, `$table`, `$columns`, `$count`, `$seen`,
   `$values`, `$when`, `$ms`, `$e`, `$stream`). No other `$env:` name, and none of
   `$ExecutionContext`, `$args`, `$input`, `$host`, `$PSScriptRoot`, `$MyInvocation`, `$profile`.
10. The only string literals are those of §3.1 and §3.2.
11. None of these tokens occurs anywhere, as a member, word or literal: `Body`, `HTMLBody`,
    `RTFBody`, `Attachments`, `Items`, `Restrict`, `Find`, `FindRow`, `Sort`, `GetArray`,
    `GetItemFromID`, `PropertyAccessor`, `Recipients`, `Send`, `Delete`, `Move`, `Copy`, `Save`,
    `SaveAs`, `Display`, `Close`, `UnRead`, `Categories`, `Logon`, `Logoff`, `Quit`,
    `CreateItem`, `CreateObject`, `GetDefaultFolder`, `GetRootFolder`, `Folders`, `AddStore`,
    `RemoveStore`, `AdvancedSearch`, `ActiveExplorer`, `ActiveInspector`, `Explorers`,
    `Inspectors`, `SendKeys`, `AppActivate`, `Invoke`, `InvokeMember`, `Create`, `ScriptBlock`,
    `Activator`, `Assembly`, `Reflection`, `Registry`, `Start`, `Shell`, `WScript`, `ComObject`,
    `File`, `Net`, `Http`, `Web`. (`http` occurs only inside the five column-name literals, which
    rule 13 fixes.)
12. What is reached from `$app`, `$session`, `$store`, `$folder`, `$table` and `$columns` is
    exactly this, in this order: `$app.Session`, `$session.CurrentProfileName`,
    `$session.Stores`, `$store.StoreID`, `$session.GetFolderFromID`, `$folder.EntryID`,
    `$folder.StoreID`, `$folder.GetTable`, `$table.Columns`, `$columns.RemoveAll`,
    `$columns.Add` six times, `$table.GetRowCount`, `$table.EndOfTable`,
    `$table.GetNextRow().GetValues`, `$table.GetRowCount`. Another store's folders or an
    application-wide list would use only listed terms, so rule 4 alone does not stop it.
13. The arguments of `GetTable` are the empty literal and `0`. The arguments of the six `Add`
    calls are, in order, `EntryID` and the five `http://schemas.microsoft.com/mapi/proptag/`
    literals of §3.2. The argument of `GetFolderFromID` is `$wantFolder, $storeId`.
14. The script is ASCII, at most 8 KiB, and is, character for character, the text of §3.1 and
    §3.2 and of `docs/verification/windows.md`: a change to it is a change to what was reviewed.
15. `FixedScript` cannot be constructed outside the crate (a `compile_fail` documentation test).

## 4. The answer

ASCII. Lines are separated by one line feed (U+000A). One trailing line feed after `end` is
accepted; nothing else may follow, and no carriage return or byte-order mark is accepted
anywhere. At most `MAX_ANSWER_BYTES`.

```text
sammy-outlook 1
ok <n>
<id> <ms> <subject> <name> <type> <address>        (exactly n lines)
end
```

or

```text
sammy-outlook 1
error <kind>
end
```

| Element | Form |
| --- | --- |
| `<n>` | Decimal, no sign, no leading zero except `0` itself, at most `MAX_MESSAGES`. |
| `<id>` | Hex text (below), 1 to 512 code units. Outlook's identifier for the message, as text. |
| `<ms>` | Optional `-`, then 1 to 16 decimal digits, no leading zero except `0` itself; `-0` is refused. Milliseconds since 1970-01-01T00:00:00Z. |
| `<subject>`, `<name>` | `-` (absent), `=` (empty) or hex text of 1 to 512 code units. |
| `<type>` | `-`, `=` or hex text of 1 to 16 code units. |
| `<address>` | `-`, `=` or hex text of 1 to 640 code units. |
| hex text | Groups of four lowercase hexadecimal digits, one group per UTF-16 code unit, no separator. |
| `<kind>` | `not-running`, `new-outlook`, `not-reachable`, `profile-mismatch`, `store-missing`, `store-ambiguous`, `folder-missing`, `too-many`, `changed`, `internal`, or `hresult ` followed by an optional `-` and 1 to 10 decimal digits. |

The six fields of a message line are separated by exactly one space. The parser accepts exactly
this grammar. Anything else is `ProviderFailure`, and no message of the answer is used. The
parser never panics and allocates no more than the answer's size allows.

The profile value of `SAMMY_OUTLOOK_PROFILE` uses the same hex text.

## 5. Normalization (platform-neutral Rust)

| Field | Rule |
| --- | --- |
| Text decoding | UTF-16 code units to characters; an unpaired surrogate becomes U+FFFD. Nothing is trimmed, case-folded or normalized. Control characters are kept as Outlook gave them (issue #24 is open). |
| `subject` | Absent or empty gives the empty text. Then `MessageSummary::new` cuts it to 255 characters. |
| `sender.name` | Absent or empty: null. Otherwise the text as given; `Sender::new` cuts it to 255 characters. |
| `sender.address` | The address text, if the type decodes to exactly `SMTP` and the address is present and not empty; otherwise null (issue #20). `Sender::new` cuts it to 320 characters. Nothing is parsed out of the name. |
| `received_at` | `floor(ms / 1000)` seconds, formatted as `YYYY-MM-DDTHH:MM:SSZ` in the proleptic Gregorian calendar. Cut, never rounded. A year outside 0000 to 9999 is `ProviderFailure`. |
| `id` | `digest(store, folder, native)` as 16 lowercase hexadecimal digits, where `store` and `folder` are the binding's two values. `ProcessKey` hashes the three texts, each preceded by its length, with a key drawn once per process. |

The same native identifier twice in one answer, or two messages with one digest, is
`ProviderFailure`.

## 6. Outcomes

| What happened | `MailError` | Source of the mapping |
| --- | --- | --- |
| `TransportError::Unsupported` | `Unsupported` | decision 02 §12 |
| The binding's account is not 64 lowercase hexadecimal digits, or its mailbox is not 2 to 256 hexadecimal digits | `UnknownMailbox`, no transport call | decision 02 §5 ("identifies no mailbox") |
| `TransportError::NotStarted` | `Unavailable` | decision 02 §12 ("not installed ... no usable profile") |
| `TransportError::TimedOut` | `Unavailable` | decision 02 §5 ("did not answer in time") |
| `TransportError::TooLarge`, kind `too-many` | `Unsupported` | decision 02 §12 (matching and ordering cannot be met) |
| kind `not-running`, `not-reachable`, `profile-mismatch` | `Unavailable` | decision 02 §12 ("not installed, not running or has no usable profile") |
| kind `new-outlook` | `Unsupported` | decision 02 §11, §12 |
| kind `store-missing`, `store-ambiguous`, `folder-missing` | `UnknownMailbox` | decision 02 §5 ("identifies no mailbox or more than one") |
| kind `hresult -2147221246` (`MAPI_E_NOT_SUPPORTED`) | `PermissionRequired` | M3 (the guard's Deny returns this error); the number is unverified (NW05) |
| kind `changed`, `internal`, any other `hresult` number | `ProviderFailure` | decision 02 §5 |
| An answer outside §4 (including an empty one, as when PowerShell could not run the script), a duplicate, a year out of range | `ProviderFailure` | |
| A poisoned lock | `ProviderFailure` | |

`UnknownMessage` is never produced.

**Order when several apply** (the first is the answer; proposed for issue #23): not Windows; a
binding of the wrong form; the helper cannot be started; classic Outlook not running (with new
Outlook running: `unsupported`); not reachable; another profile; store; folder; the guard's
refusal; over the bound; any other failure. A deadline or an oversized answer ends the call
wherever it is.

## 7. One search

1. Count the call.
2. Read `Authorized::binding()`. Nothing of `Authorized::request()` is read before step 7.
3. Check the binding's shape (§6, second row). If it fails, return `UnknownMailbox`; the
   transport is not called.
4. Take the lock (one call at a time). Build the `Target` from the provider's `Profile` and the
   binding.
5. `transport.run(FixedScript::search(), &target)`; map a transport error (§6).
6. Parse (§4); map an error answer (§6). Normalize every message (§5) into a `MessageSummary`.
7. Keep those whose `subject()`, as cut, contains `subject_contains` with ASCII letters compared
   without regard to case.
8. Sort by `received_at` descending, then `id` ascending by bytes.
9. Keep the first `limit`. Return.

The provider reads no clock, file or environment variable, holds no policy and keeps no message
after returning.

## 8. Bounds

| Name | Value | Why |
| --- | --- | --- |
| `MAX_MESSAGES` | 5,000 | A guess, as for Apple Mail; tuned after NW18. The same number is in the script. |
| `MAX_ANSWER_BYTES` | 48 MiB (50,331,648) | 5,000 lines of at most about 8.8 KiB |
| `DEADLINE` | 30 seconds | Research R14; includes PowerShell's start-up |
| Values | 3: the profile, at most 256 characters (1,024 to 2,048 hex digits); the store, 64 digits; the folder, at most 256 digits | `MAX_TARGET` of the policy core |
| Script | at most 8 KiB | Windows limits a command line to about 32,000 characters (unverified) |

## 9. The host

`OutlookHost` (in the root package, `src/provider.rs`):

| Field | Value |
| --- | --- |
| `capabilities.search` | `Supported` if `sammy_mail_outlook::SUPPORTED`, else `Unsupported` |
| `capabilities.read` | `Unsupported` |
| `os_permission` | `Granted`, always. Outlook has no per-application grant to ask about; a refusal by the Object Model Guard is found at dispatch and returned by the provider as `PermissionRequired` (research R9). |
