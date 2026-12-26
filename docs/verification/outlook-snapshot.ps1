# READ-ONLY. NOT PART OF THE PRODUCT. NEVER RUN BY SAMMY.
# It has never been run against Outlook, by anyone.
#
# For a person on a prepared Windows host (docs/verification/windows.md, rows NW11 and NW13). It
# attaches to a classic Outlook that is already running, never starts it, changes nothing, opens
# no item, and reads no subject, sender or message text. Read it, then paste its text into a
# PowerShell window. Do not change the execution policy to run it as a file. The lines are kept
# in $snapshot; to keep them in a file:
#   $snapshot | Set-Content -Encoding ascii before.txt
#
# Use it only with the test profile that holds synthetic mail. It prints, to a depth of three
# under each store:
#   folder <EntryID> items <n> unread <n>
#   item <folder EntryID> <item EntryID> unread <0|1>
$snapshot = & {
  $ErrorActionPreference = 'Stop'
  function Walk($folder, $depth) {
    $id = [System.String]$folder.EntryID
    'folder {0} items {1} unread {2}' -f $id, $folder.Items.Count, $folder.UnReadItemCount
    $table = $folder.GetTable('', 0)
    $columns = $table.Columns
    $null = $columns.RemoveAll()
    $null = $columns.Add('EntryID')
    $null = $columns.Add('UnRead')
    while (-not $table.EndOfTable) {
      $values = $table.GetNextRow().GetValues()
      'item {0} {1} unread {2}' -f $id, $values[0], [System.Int32][System.Boolean]$values[1]
    }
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
  foreach ($store in $session.Stores) {
    foreach ($child in $store.GetRootFolder().Folders) { Walk $child 1 }
  }
}
$snapshot
