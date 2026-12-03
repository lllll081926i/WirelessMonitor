$base = 'HKLM:\SYSTEM\CurrentControlSet\Enum\HID'
Get-ChildItem $base | Where-Object { $_.PSChildName -like 'VID_260D*' } | ForEach-Object {
  $vid = $_.PSChildName
  Get-ChildItem $_.PSPath | ForEach-Object {
    $inst = $_.PSChildName
    $dp = Join-Path $_.PSPath 'Device Parameters'
    $rd = (Get-ItemProperty -Path $dp -Name ReportDescriptor -ErrorAction SilentlyContinue).ReportDescriptor
    if ($rd) {
      "=== $vid $inst  len=$($rd.Length)"
      ($rd | ForEach-Object { $_.ToString('X2') }) -join ' '
    }
  }
}
