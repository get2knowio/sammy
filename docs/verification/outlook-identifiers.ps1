# READ-ONLY. NOT PART OF THE PRODUCT. NEVER RUN BY SAMMY.
# It has never been run against Outlook, by anyone.
#
# For a person on a prepared Windows host (docs/verification/windows.md, row NW03). It attaches
# to a classic Outlook that is already running, never starts it, changes nothing, and reads no
# subject, sender or message text. Read it, then paste its text into a PowerShell window. Do not
# change the execution policy to run it as a file.
#
# Use it only with the test profile that holds synthetic mail. It prints:
#   profile <name>
#   store <fingerprint> <length of StoreID> <name of the store>
#   folder <EntryID> <length> <folder path>          (to a depth of three under each store)
& {
  $ErrorActionPreference = 'Stop'
  function Digest($text) {
    $sha = [System.Security.Cryptography.SHA256CryptoServiceProvider]::new()
    $bytes = $sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes([System.String]$text))
    $out = [System.Text.StringBuilder]::new()
    foreach ($byte in $bytes) {
      $null = $out.Append($byte.ToString('x2'))
    }
    return $out.ToString()
  }
  function Walk($folder, $depth) {
    $id = [System.String]$folder.EntryID
    'folder {0} {1} {2}' -f $id, $id.Length, $folder.FolderPath
    if ($depth -lt 3) {
      foreach ($child in $folder.Folders) { Walk $child ($depth + 1) }
    }
  }
  if ([System.Diagnostics.Process]::GetProcessesByName('OUTLOOK').Length -eq 0) {
    'classic Outlook is not running: nothing was done'
    return
  }
  $app = [System.Runtime.InteropServices.Marshal]::GetActiveObject('Outlook.Application')
  $session = $app.Session
  'profile {0}' -f $session.CurrentProfileName
  foreach ($store in $session.Stores) {
    $storeId = [System.String]$store.StoreID
    'store {0} {1} {2}' -f (Digest $storeId), $storeId.Length, $store.DisplayName
    foreach ($child in $store.GetRootFolder().Folders) { Walk $child 1 }
  }
}
