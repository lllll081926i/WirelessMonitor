$base = 'HKLM:\SYSTEM\CurrentControlSet\Enum\HID'
Get-ChildItem $base | Where-Object { $_.PSChildName -like 'VID_260D*' } | ForEach-Object {
  $vid = $_.PSChildName
  Get-ChildItem $_.PSPath | Where-Object { $_.PSChildName -like '9&*' } | ForEach-Object {
    $inst = $_.PSChildName
    $pf = $_.PSPath + '\Device Parameters'
    Write-Output "--- $vid $inst"
    Get-ItemProperty -LiteralPath $pf -ErrorAction SilentlyContinue | Get-Member -MemberType NoteProperty | ForEach-Object { $_.Name }
  }
}
