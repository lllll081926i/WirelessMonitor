// GameSirBatteryReader.cs —— 读取 GameSir C3 / Cyclone 3 电量（Win32 HID，无第三方依赖）
//
// 协议（逆向自 GameSir Connect 1.17.5）：
//   写 65 字节: 00 20 00 04 24 + 60 x 00
//   读 64 字节: 可选剥离前导 0x00 后, [0]=0x20, [2]=length,
//               校验 = sum(frame[0..length-2]) & 0xFF == frame[length-1]
//               电量 = frame[21] (0..100), USB/充电在位 = frame[22]
//
// 用法：
//   var info = new GameSirBatteryReader().Read();
//   Console.WriteLine($"{info.Battery}% charging={info.Charging} fw={info.Firmware}");
//
// 编译：
//   dotnet new console && copy BatteryReader.cs . && dotnet run
// 或
//   csc.exe /out:gsbattery.exe BatteryReader.cs

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Linq;
using System.Text;
using Microsoft.Win32;

namespace GameSir
{
    public sealed class BatteryInfo
    {
        public int Battery { get; set; }            // 0..100
        public bool Charging { get; set; }          // true = USB/充电底座在位
        public string Mac { get; set; } = "";
        public ushort FirmwareRaw { get; set; }
        public string Firmware { get; set; } = "";
        public ushort ProtocolVersion { get; set; }
        public int Year { get; set; }
        public int Month { get; set; }
        public int Day { get; set; }
        public string Path { get; set; } = "";
        public int ProductId { get; set; }
        public string Link => ProductId switch
        {
            0x10ED => "USB 有线",
            0x10EF => "2.4G 接收器",
            _ => $"pid 0x{ProductId:X4}"
        };

        public override string ToString() =>
            $"{Battery}% ({Link}) charging={Charging} mac={Mac} fw={Firmware}";
    }

    public sealed class GameSirBatteryReader : IDisposable
    {
        // ---------- Win32 ----------
        const uint GENERIC_READ = 0x80000000;
        const uint GENERIC_WRITE = 0x40000000;
        const uint FILE_SHARE_READ = 0x00000001;
        const uint FILE_SHARE_WRITE = 0x00000002;
        const uint OPEN_EXISTING = 3;
        const uint FILE_ATTRIBUTE_NORMAL = 0x80;

        static readonly IntPtr INVALID_HANDLE_VALUE = new IntPtr(-1);

        [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
        static extern IntPtr CreateFileW(string lpFileName, uint dwDesiredAccess, uint dwShareMode,
            IntPtr lpSecurityAttributes, uint dwCreationDisposition, uint dwFlagsAndAttributes,
            IntPtr hTemplateFile);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool WriteFile(IntPtr hFile, byte[] lpBuffer, uint nBytesToWrite,
            out uint lpNumberOfBytesWritten, IntPtr lpOverlapped);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool ReadFile(IntPtr hFile, byte[] lpBuffer, uint nBytesToRead,
            out uint lpNumberOfBytesRead, IntPtr lpOverlapped);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool CloseHandle(IntPtr hObject);

        [DllImport("hid.dll", SetLastError = true)]
        static extern bool HidD_SetNumInputBuffers(IntPtr hDevice, uint numberBuffers);

        [DllImport("hid.dll")]
        static extern bool HidD_GetPreparsedData(IntPtr hDevice, out IntPtr preparsedData);

        [DllImport("hid.dll")]
        static extern bool HidD_FreePreparsedData(IntPtr preparsedData);

        // ---------- 常量 ----------
        const int VID = 0x3537;
        const int USAGE_PAGE_C3 = 0xFF7A;   // 65402
        const int USAGE_C3 = 0x0001;
        const byte CMD_BASEINFO = 0x20;
        const int DEFAULT_TIMEOUT_MS = 1800;

        // HID 设备接口类 GUID
        const string HID_INTERFACE_CLASS =
            @"SYSTEM\CurrentControlSet\Control\DeviceClasses\{4d1e55b2-f16f-11cf-88cb-001111000030}";

        public int TimeoutMs { get; set; } = DEFAULT_TIMEOUT_MS;

        // ---------- 枚举 ----------
        public static List<(string Path, int Pid)> EnumerateGameSirHidPaths()
        {
            var list = new List<(string, int)>();
            using var root = Registry.LocalMachine.OpenSubKey(HID_INTERFACE_CLASS);
            if (root == null) return list;

            foreach (var sub in root.GetSubKeyNames())
            {
                if (sub.IndexOf("vid_3537", StringComparison.OrdinalIgnoreCase) < 0)
                    continue;

                // 形如 ##?#HID#VID_3537&PID_10EF&MI_02#7&...#{guid}
                string p = sub.StartsWith("##?#") ? "\\\\?\\" + sub.Substring(4) : sub;
                p = p.Replace('#', '\\');

                int pid = 0;
                int i = p.IndexOf("pid_", StringComparison.OrdinalIgnoreCase);
                if (i >= 0 && i + 8 <= p.Length &&
                    int.TryParse(p.Substring(i + 4, 4),
                                 System.Globalization.NumberStyles.HexNumber,
                                 null, out int parsed))
                {
                    pid = parsed;
                }
                list.Add((p, pid));
            }
            return list;
        }

        // ---------- 报文 ----------
        static byte[] BuildBatteryQuery()
        {
            var f = new byte[65];
            f[0] = 0x00;   // report id
            f[1] = CMD_BASEINFO;
            f[2] = 0x00;   // action Query
            f[3] = 0x04;   // length
            f[4] = (byte)((CMD_BASEINFO + 0x00 + 0x04) & 0xFF);   // 0x24
            return f;
        }

        public static string FormatFirmware(ushort v)
        {
            int[] n = { (v >> 12) & 0xF, (v >> 8) & 0xF, (v >> 4) & 0xF, v & 0xF };
            foreach (var d in n) if (d > 9) return "0.00";
            return $"{n[0] * 10 + n[1]}.{n[2] * 10 + n[3]:D2}";
        }

        // ---------- 读取 ----------
        public BatteryInfo Read()
        {
            var paths = EnumerateGameSirHidPaths();
            if (paths.Count == 0)
                throw new InvalidOperationException(
                    "未找到 GameSir HID 接口 (VID 0x3537)。请连接手柄并退出 GameSir Connect。");

            var errors = new StringBuilder();
            foreach (var (path, pid) in paths)
            {
                try
                {
                    return ReadFromPath(path, pid);
                }
                catch (Exception ex)
                {
                    errors.AppendLine($"  pid=0x{pid:X4}: {ex.Message}");
                }
            }
            throw new InvalidOperationException(
                "所有接口都未应答电量查询：\n" + errors +
                "提示：1) 退出 GameSir Connect；2) 蓝牙模式下可能无此接口，见 docs/03_connection_modes.md");
        }

        public static BatteryInfo ReadFromPath(string path, int pid = 0)
        {
            return new GameSirBatteryReader().ReadFromPathInternal(path, pid);
        }

        BatteryInfo ReadFromPathInternal(string path, int pid)
        {
            IntPtr h = CreateFileW(path, GENERIC_READ | GENERIC_WRITE,
                                   FILE_SHARE_READ | FILE_SHARE_WRITE,
                                   IntPtr.Zero, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, IntPtr.Zero);
            if (h == INVALID_HANDLE_VALUE)
            {
                throw new InvalidOperationException(
                    $"CreateFile 失败 (Win32 {Marshal.GetLastWin32Error()})：{path}");
            }

            try
            {
                HidD_SetNumInputBuffers(h, 64);

                var query = BuildBatteryQuery();
                if (!WriteFile(h, query, (uint)query.Length, out _, IntPtr.Zero))
                {
                    throw new InvalidOperationException(
                        $"WriteFile 失败 (Win32 {Marshal.GetLastWin32Error()})");
                }

                var buf = new byte[64];
                var sw = Stopwatch.StartNew();
                while (sw.ElapsedMilliseconds < TimeoutMs)
                {
                    if (!ReadFile(h, buf, (uint)buf.Length, out uint n, IntPtr.Zero) || n < 4)
                        continue;

                    int off = (buf[0] == 0x00 && buf[1] == CMD_BASEINFO) ? 1 : 0;
                    if (buf[off] != CMD_BASEINFO) continue;

                    int len = buf[off + 2];
                    if (len < 4 || off + len > n) continue;

                    int sum = 0;
                    for (int i = 0; i < len - 1; i++) sum = (sum + buf[off + i]) & 0xFF;
                    if (sum != buf[off + len - 1]) continue;

                    int payloadOff = off + 3;
                    if (len - 1 - payloadOff < 20) continue;

                    var mac = string.Join(":", new[]
                    {
                        buf[payloadOff + 0], buf[payloadOff + 1], buf[payloadOff + 2],
                        buf[payloadOff + 3], buf[payloadOff + 4], buf[payloadOff + 5],
                    }.Select(b => b.ToString("X2")));

                    ushort fw = (ushort)(buf[payloadOff + 10] | (buf[payloadOff + 11] << 8));

                    return new BatteryInfo
                    {
                        Battery = buf[payloadOff + 18],
                        Charging = buf[payloadOff + 19] != 0,
                        Mac = mac,
                        FirmwareRaw = fw,
                        Firmware = FormatFirmware(fw),
                        ProtocolVersion = (ushort)(buf[payloadOff + 16] | (buf[payloadOff + 17] << 8)),
                        Year = buf[payloadOff + 12] | (buf[payloadOff + 13] << 8),
                        Month = buf[payloadOff + 14],
                        Day = buf[payloadOff + 15],
                        Path = path,
                        ProductId = pid,
                    };
                }

                throw new TimeoutException($"设备无响应（{TimeoutMs} ms）");
            }
            finally
            {
                CloseHandle(h);
            }
        }

        public void Dispose() { }
    }
}
