//! The one text Sammy asks Windows PowerShell to run (contracts/outlook-provider.md §3). It is
//! the only Outlook text in the product, and `tests/script.rs` holds every token of it to a list.
//!
//! **It has never run against Outlook.**
//!
//! A change here is a change to what was reviewed: the contract and
//! `docs/verification/windows.md` carry the same text, and a test compares them.

/// The fixed script. There is one value of it, [`FixedScript::search`], and no other way to
/// make one:
///
/// ```
/// let script = sammy_mail_outlook::FixedScript::search();
/// assert!(script.text().ends_with("Emit (Main)"));
/// ```
///
/// ```compile_fail
/// let script = sammy_mail_outlook::FixedScript {
///     entry: "",
///     body: "",
/// };
/// ```
#[derive(Debug)]
pub struct FixedScript {
    entry: &'static str,
    body: &'static str,
}

impl FixedScript {
    /// The script of `mail.search`.
    #[must_use]
    pub fn search() -> Self {
        Self {
            entry: ENTRY,
            body: BODY,
        }
    }

    /// The three functions that name the application and how it is found.
    #[must_use]
    pub fn entry(&self) -> &'static str {
        self.entry
    }

    /// Everything else. It names no application.
    #[must_use]
    pub fn body(&self) -> &'static str {
        self.body
    }

    /// The text that is run: the entry, a line feed and the body.
    #[must_use]
    pub fn text(&self) -> String {
        format!("{}\n{}", self.entry, self.body)
    }
}

const ENTRY: &str = r#"function Classic { return [System.Diagnostics.Process]::GetProcessesByName('OUTLOOK').Length }
function Modern { return [System.Diagnostics.Process]::GetProcessesByName('olk').Length }
function Locate { return [System.Runtime.InteropServices.Marshal]::GetActiveObject('Outlook.Application') }"#;

const BODY: &str = r#"$ErrorActionPreference = 'Stop'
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
Emit (Main)"#;
