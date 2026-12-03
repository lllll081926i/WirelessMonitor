<#
.SYNOPSIS
    读取 GameSir C3 / Cyclone 3 电量（纯 PowerShell，无需 Python）。

.DESCRIPTION
    协议逆向自 GameSir Connect 1.17.5：
      写 65 字节: 00 20 00 04 24 + 60 x 00
      读 64 字节: 可选剥离前导 0x00 后，[0]=0x20 指令, [2]=length,
                  校验 = sum(frame[0..length-2]) & 0xFF,
                  电量 = frame[21]  (0..100)
                  USB   = frame[22]  (1 = USB/充电在位)

    工作方式：
      1. 从注册表 HID 设备接口类 {4d1e55b2-f16f-11cf-88cb-001111000030} 枚举
         vid_3537 的所有接口路径（不依赖 pid，有线/2.4G 通用）；
      2. 逐个尝试发送电量查询，能正确应答的那个就是配置接口。

.EXAMPLE
    .\read_battery.ps1
    .\read_battery.ps1 -Json
    .\read_battery.ps1 -Watch 10
    .\read_battery.ps1 -Field battery
#>

[CmdletBinding()]
param(
    [switch]$Json,
    [double]$Watch = 0,
    [ValidateSet('', 'battery', 'charging', 'mac')]
    [string]$Field = '',
    [int]$TimeoutMs = 1800
)

$ErrorActionPreference = 'Stop'

# ---------------------------------------------------------------- P/Invoke
if (-not ('GsHid' -as [type])) {
    Add-Type -Namespace '' -Name 'GsHid' -MemberDefinition @'
[DllImport("kernel32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
public static extern IntPtr CreateFileW(string lpFileName, uint dwDesiredAccess,
    uint dwShareMode, IntPtr lpSecurityAttributes, uint dwCreationDisposition,
    uint dwFlagsAndAttributes, IntPtr hTemplateFile);

[DllImport("kernel32.dll", SetLastError=true)]
public static extern bool WriteFile(IntPtr hFile, byte[] lpBuffer, uint nBytesToWrite,
    out uint lpNumberOfBytesWritten, IntPtr lpOverlapped);

[DllImport("kernel32.dll", SetLastError=true)]
public static extern bool ReadFile(IntPtr hFile, byte[] lpBuffer, uint nBytesToRead,
    out uint lpNumberOfBytesRead, IntPtr lpOverlapped);

[DllImport("kernel32.dll", SetLastError=true)]
public static extern bool CloseHandle(IntPtr hObject);

[DllImport("hid.dll", SetLastError=true)]
public static extern bool HidD_SetNumInputBuffers(IntPtr hDevice, uint numberBuffers);
'@
}

# 注意：0x80000000 在 PowerShell 中会被当作 int32 得到负值，P/Invoke 的 uint 参数会转换失败，必须显式转 [uint32]
$GENERIC_READ   = [uint32]0x80000000
$GENERIC_WRITE  = [uint32]0x40000000
$FILE_SHARE_RW  = 0x00000003
$OPEN_EXISTING  = 3

# ---------------------------------------------------------------- 设备枚举
function Get-GameSirHidPaths {
    # HID 设备接口类 GUID；其下每个子键名就是 \\?\hid#... 路径（'#' 需换成 '\'）
    $root = 'HKLM:\SYSTEM\CurrentControlSet\Control\DeviceClasses\{4d1e55b2-f16f-11cf-88cb-001111000030}'
    if (-not (Test-Path $root)) { return @() }

    $paths = @()
    foreach ($k in Get-ChildItem -Path $root -ErrorAction SilentlyContinue) {
        $name = $k.PSChildName
        if ($name -notmatch 'vid_3537') { continue }
        # ##?#HID#VID_3537&PID_10EF&MI_02#...  ->  \\?\HID#VID_3537&PID_10EF&MI_02#...
        # 设备接口符号链接里的 '#' 是分隔符，不能换成 '\'（换成 '\' 后 CreateFile 报 Win32 2）
        $path = $name -replace '^##\?#', '\\?\'
        $paths += [pscustomobject]@{
            Path    = $path
            Pid     = if ($name -match 'pid_([0-9a-fA-F]{4})') { [Convert]::ToInt32($Matches[1], 16) } else { 0 }
            Raw     = $name
        }
    }
    return $paths
}

# ---------------------------------------------------------------- 报文
function New-BatteryQuery {
    $f = New-Object byte[] 65
    $f[0] = 0x00   # report id
    $f[1] = 0x20   # cmd BaseInfo
    $f[2] = 0x00   # action Query
    $f[3] = 0x04   # length
    $f[4] = 0x24   # checksum = 0x20+0x00+0x04
    return $f
}

function Format-Firmware([int]$v) {
    $n = @((($v -shr 12) -band 0xF), (($v -shr 8) -band 0xF),
           (($v -shr 4) -band 0xF), ($v -band 0xF))
    if ($n | Where-Object { $_ -gt 9 }) { return '0.00' }
    return ('{0}.{1:D2}' -f ($n[0] * 10 + $n[1]), ($n[2] * 10 + $n[3]))
}

# ---------------------------------------------------------------- 读电量
function Read-GsBattery([string]$Path) {
    $h = [GsHid]::CreateFileW($Path, ($GENERIC_READ -bor $GENERIC_WRITE),
                              $FILE_SHARE_RW, [IntPtr]::Zero, $OPEN_EXISTING, 0, [IntPtr]::Zero)
    if ($h -eq [IntPtr](-1)) {
        throw ("CreateFile 失败 (Win32 {0}): {1}" -f [Runtime.InteropServices.Marshal]::GetLastWin32Error(), $Path)
    }
    try {
        [void][GsHid]::HidD_SetNumInputBuffers($h, 64)

        $q = New-BatteryQuery
        $written = 0
        if (-not [GsHid]::WriteFile($h, $q, [uint32]$q.Length, [ref]$written, [IntPtr]::Zero)) {
            throw ("WriteFile 失败 (Win32 {0})" -f [Runtime.InteropServices.Marshal]::GetLastWin32Error())
        }

        $buf = New-Object byte[] 64
        $sw = [Diagnostics.Stopwatch]::StartNew()
        $read = 0
        while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
            $n = 0
            if (-not [GsHid]::ReadFile($h, $buf, [uint32]$buf.Length, [ref]$n, [IntPtr]::Zero)) { continue }
            if ($n -lt 4) { continue }

            $frame = $buf[0..($n - 1)]
            if ($frame[0] -eq 0x00 -and $frame[1] -eq 0x20) {
                $frame = $frame[1..($frame.Length - 1)]
            }
            if ($frame[0] -ne 0x20) { continue }

            $len = [int]$frame[2]
            if ($len -lt 4 -or $len -gt $frame.Length) { continue }

            $sum = 0
            for ($i = 0; $i -lt $len - 1; $i++) { $sum = ($sum + $frame[$i]) -band 0xFF }
            if ($sum -ne $frame[$len - 1]) { continue }

            $payload = $frame[3..($len - 2)]
            if ($payload.Length -lt 20) { continue }

            $mac = ($payload[0..5] | ForEach-Object { '{0:X2}' -f $_ }) -join ':'
            return [pscustomobject]@{
                Battery      = [int]$payload[18]
                Charging     = ([int]$payload[19] -ne 0)
                Mac          = $mac
                FirmwareRaw  = [int]($payload[10] -bor ($payload[11] -shl 8))
                Firmware     = (Format-Firmware ([int]($payload[10] -bor ($payload[11] -shl 8))))
                Path         = $Path
            }
        }
        throw ("设备无响应（{0} ms）" -f $TimeoutMs)
    }
    finally {
        [void][GsHid]::CloseHandle($h)
    }
}

function Get-C3Battery {
    $paths = Get-GameSirHidPaths
    if (-not $paths) {
        throw '未找到 GameSir HID 接口 (VID 0x3537)。请连接手柄并退出 GameSir Connect。'
    }
    $errors = @()
    foreach ($p in $paths) {
        try {
            return (Read-GsBattery $p.Path)
        } catch {
            $errors += ("  pid=0x{0:X4}: {1}" -f $p.Pid, $_.Exception.Message)
        }
    }
    $msg = "所有接口都没能应答电量查询：`n" + ($errors -join "`n") +
           "`n提示：1) 退出 GameSir Connect；2) 蓝牙模式下该接口可能不存在，见 docs/03_connection_modes.md"
    throw $msg
}

# ---------------------------------------------------------------- 主流程
try {
    while ($true) {
        $r = Get-C3Battery
        if ($Field -eq 'battery')      { Write-Output $r.Battery }
        elseif ($Field -eq 'charging') { Write-Output ([int]$r.Charging) }
        elseif ($Field -eq 'mac')      { Write-Output $r.Mac }
        elseif ($Json) {
            $r | Select-Object Battery, Charging, Mac, Firmware, FirmwareRaw, Path |
                 ConvertTo-Json -Depth 3
        } else {
            $link = switch ($r.Path) {
                { $_ -match 'pid_10ed' } { 'USB 有线 (0x10ED)'; break }
                { $_ -match 'pid_10ef' } { '2.4G 接收器 (0x10EF)'; break }
                default { '未知连接' }
            }
            $state = if ($r.Charging) { 'USB/充电在位' } else { '电池供电' }
            Write-Output ("电量   : {0}%" -f $r.Battery)
            Write-Output ("状态   : {0}" -f $state)
            Write-Output ("连接   : {0}" -f $link)
            Write-Output ("MAC    : {0}" -f $r.Mac)
            Write-Output ("固件   : {0}" -f $r.Firmware)
        }

        if ($Watch -le 0) { break }
        Start-Sleep -Seconds $Watch
    }
    exit 0
}
catch {
    Write-Error $_.Exception.Message
    exit 1
}
