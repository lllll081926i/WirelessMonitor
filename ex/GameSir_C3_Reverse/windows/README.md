# GameSir C3 电量读取 —— Windows 原生实现（C# / Win32）

两个文件，任选其一：

| 文件 | 需要什么 | 适用 |
|---|---|---|
| `Read-Battery.ps1` | 只要 PowerShell 5.1+（Win10/11 自带） | 快速验证，无需编译 |
| `BatteryReader.cs` | .NET SDK（或 `csc.exe`） | 集成进自己的 Windows 程序 |

---

## 1. PowerShell 脚本

```powershell
# 基本用法
powershell -ExecutionPolicy Bypass -File .\Read-Battery.ps1

# 输出示例
# 电量   : 87%
# 状态   : 电池供电
# 连接   : 2.4G 接收器 (0x10EF)
# MAC    : 11:22:33:44:55:66
# 固件   : 1.10

# 只要数字（给批处理/其他程序用）
powershell -ExecutionPolicy Bypass -File .\Read-Battery.ps1 -Field battery

# JSON
powershell -ExecutionPolicy Bypass -File .\Read-Battery.ps1 -Json

# 每 10 秒刷新
powershell -ExecutionPolicy Bypass -File .\Read-Battery.ps1 -Watch 10
```

**它做了什么**

1. 读注册表 `HKLM\SYSTEM\CurrentControlSet\Control\DeviceClasses\{4d1e55b2-f16f-11cf-88cb-001111000030}`
   枚举所有 `vid_3537` 的 HID 接口（这是 HID 设备接口类 GUID，Windows 上等价于按 VID 枚举）；
2. 逐个 `CreateFileW` 打开，发 `00 20 00 04 24` + 60 字节 0；
3. 校验应答，取 `frame[21]` 作电量；
4. 第一个成功应答的接口即为配置接口（不依赖 pid，有线/2.4G 通用）。

**注意**
- 需要 `-ExecutionPolicy Bypass`（脚本未签名）。
- 若 `hid.dll` 的 `HidD_SetNumInputBuffers` 调用失败可忽略（非致命）。
- 若所有接口都超时，说明接口被 GameSir Connect 占用 —— 先退出它。

---

## 2. C# 类（可直接编译）

见 `BatteryReader.cs`，核心 API：

```csharp
using var reader = new GameSirBatteryReader();
var info = reader.Read();          // 自动找接口 + 查询
Console.WriteLine($"{info.Battery}%  charging={info.Charging}");

// 或指定路径
var info2 = GameSirBatteryReader.ReadFromPath(@"\\?\hid#vid_3537&pid_10ef&mi_02#...");
```

编译（.NET SDK）：

```bash
dotnet new console -o gsbattery && cd gsbattery
copy ..\BatteryReader.cs .
# 把 Program.cs 换成示例内容
dotnet run
```

或用系统自带 csc（.NET Framework）：

```powershell
C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe /out:gsbattery.exe BatteryReader.cs
```

---

## 3. 为什么不用 `System.Management` / WMI

可以，但慢且需要额外筛选 HID 的 usagePage（WMI 不直接暴露）。
直接 `CreateFileW` 最快，且和 hidapi 行为一致。

---

## 4. 与 Python 版的关系

两条实现**共用同一套报文**，可以互相验证：

```powershell
# 同时跑，数字应完全一致
python ..\python\scripts\read_battery.py --field battery
powershell -File .\Read-Battery.ps1 -Field battery
```

如果两者不一致，说明其中一边的 report id 处理或偏移算错了 —— 用
`docs/02_battery.md` 第 5.4 节的伪代码逐行对照。
