$base = 'HKLM:\SYSTEM\CurrentControlSet\Enum\HID'
Get-ChildItem $base | Where-Object { $_.PSChildName -like 'VID_260D*' } | ForEach-Object {
  $vid = $_.PSChildName
  Get-ChildItem $_.PSPath | ForEach-Object {
    $inst = $_.PSChildName
    $p = Join-Path $_.PSPath 'Device Parameters'
    $rd = $null
    try { $rd = (Get-ItemProperty -LiteralPath $p -Name ReportDescriptor -ErrorAction Stop).ReportDescriptor } catch {}
    if ($rd -ne $null) {
      $hex = ($rd | ForEach-Object { [int]$_ }) | ForEach-Object { '{0:X2}' -f ($_ -band 0xFF) }
      Write-Output "=== $vid $inst len=$($rd.Length)"
      Write-Output ($hex -join ' ')
    } else {
      Write-Output "=== $vid $inst <no descriptor>"
    }
  }
}
