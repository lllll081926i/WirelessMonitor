# 无线设备电量（Wireless Monitor）

[![Build](https://github.com/lllll081926i/WirelessMonitor/actions/workflows/build.yml/badge.svg)](https://github.com/lllll081926i/WirelessMonitor/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/lllll081926i/WirelessMonitor?label=latest)](https://github.com/lllll081926i/WirelessMonitor/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)

在 Windows 任务栏右下角显示无线鼠标、键盘、手柄的电量。

```
🖱 100%   ⌨ 69%   🎮 93%
🖱 ⚡     ⌨ ⚡              ← 充电中：实心闪电代替百分比
```

单文件 exe **274 KB**，常驻内存约 **2.5 MB**，纯 Rust + Win32，不装驱动、不开服务、不写系统目录。

---

## 下载

到 [Releases](https://github.com/lllll081926i/WirelessMonitor/releases/latest) 下载：

| 文件 | 说明 |
|---|---|
| `WirelessMonitor-<版本>-x64-Setup.exe` | 安装包，按用户安装，不需要管理员权限 |
| `WirelessMonitor-portable.zip` | 便携版，解压即用 |

**系统要求**：Windows 10 / 11 x64。

> 未做代码签名，首次运行 SmartScreen 会提示「已保护你的电脑」，
> 点**更多信息 → 仍要运行**即可。

---

## 现在支持的设备

| 设备 | 识别特征 | 电量来源 | 充电来源 | 状态 |
|---|---|---|---|---|
| 达尔优 A950 无线鼠标 | `260D:1074`（2.4G）/ `260D:1084`（有线） | `0xFF02` Feature 下行 + `0xFF01` Input 上行，命令 `0x04` | 应答 `body[6]` | 真机验证 |
| VGN S99 无线键盘（weisheng 家族） | `320F:5088`（2.4G）/ `320F:5055`（有线） | `0xFF1C:146` Output Report，report id `4`，命令 `26` | 按连接方式推断（该家族无充电位） | 真机验证 |
| GameSir 超新星手柄 | `3537:103E`，`0xFFA0:1` | report id `0x07` → `0x06`，命令 `0x0A/0x01` | 固件值 `255` = 充电中 | 真机验证 |

同一套协议的其它型号大概率也能用，但只在上面这三台上做过真机验证。

三台设备的**完整协议说明与最小读取脚本**在 [`examples/`](examples/) 里，
想自己写上位机或者加新设备可以直接抄。

---

## 界面与操作

**任务栏文字条**：贴在通知区域（托盘）左侧，随系统深浅色与 DPI 自动适配。

**右键菜单**（点文字条弹出）：

```
✓ 🖱 2.4G Wireless Receiver：100% · 2.4G 接收器     ← 点一行 = 显示/隐藏这台设备
✓ ⌨ VGN S99 2.4G Dongle：69% · 2.4G 接收器
─────────────────────────────────
  显示位置 ▸     右下角（通知区域左侧）/ 任务栏最左端 / 水平居中
  刷新间隔 ▸     关闭 / 5 分钟 / 10 分钟 / 15 分钟 / 30 分钟 / 1 小时 / 2 小时
─────────────────────────────────
  立即刷新
  开机自动启动
─────────────────────────────────
  退出
```

勾选状态立即生效并写盘，不用等下一轮轮询。全部取消勾选时文字条整体隐藏。

**低电量提醒**：电量掉到 `≤30%`、`≤20%`、`≤10%` 时各弹一次 Windows 原生气泡通知，共三次。
充电中不提醒；充过电电量回升后自动重置，下次没电重新提醒三轮。

---

## 电量读取的机制

**轮询节奏**

| 设备 | 频率 | 原因 |
|---|---|---|
| 鼠标 / 键盘 | 15 分钟（可调） | 电量变化很慢，没必要频繁打扰设备 |
| 手柄 | 15 秒 | 需要及时发现开关机 |

**休眠与唤醒**

无线设备休眠后不响应查询。这里不用「无脑重试」（既唤不醒设备又拖慢轮询），而是：

1. 注册 Raw Input（`RIDEV_INPUTSINK`，后台也能收到）
2. 鼠标按键 → 记录「鼠标有动作」；键盘按键 → 记录「键盘有动作」
3. 每 1 秒检查：哪台设备电量还是 `?`，且对应类别有动作，就**立即单独读它一次**

所以休眠中的鼠标按一下左键、键盘按任意键，电量是秒出的。

**掉线的处理**

- 鼠标 / 键盘：保留掉线前的电量，直到下次读成功
- 手柄：关机时 HID 集合整个从系统枚举里消失，15 秒内从任务栏撤下（不保留缓存残影）

---

## 本地存储

设置与设备缓存全部写在**程序所在目录**的 `WirelessMonitor.cfg`，纯文本，可手工编辑：

```
anchor=0
h_offset=8
v_offset=0
interval=15
device=dareu-a950	2.4G Wireless Receiver	0	100	0	1	1794969618
device=vgn-weisheng	VGN S99 2.4G Dongle	1	69	0	1	1794969618
```

字段依次是：插件 id、设备名、类别（0=鼠标 1=键盘 2=手柄）、上次电量、是否充电、是否显示、最后读取时间。

**唯一写注册表的地方**是「开机自动启动」—— 必须登记
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，这是 Windows 规定的机制，没有替代方案。

---

## 命令行

```powershell
WirelessMonitor.exe            # 启动（默认）
WirelessMonitor.exe --list     # 打印当前读到的设备与电量，然后退出
WirelessMonitor.exe --raw      # 打印每台设备的原始应答帧（排错用）
WirelessMonitor.exe --dump     # 打印系统全部 HID 集合（加新设备时用）
WirelessMonitor.exe --quit     # 关掉正在运行的实例
```

调试开关（环境变量，正常使用不需要）：

```powershell
$env:WIRELESS_MONITOR_FAKE_CHARGE="1"           # 强制所有设备显示充电状态
$env:WIRELESS_MONITOR_LOG="$env:TEMP\wm.log"     # 输出运行日志
```

---

## 加一台新设备

插件是编译期注册的，加设备 = 两步：

**1. 在 `src/plugins/` 建一个文件**，实现 `BatteryPlugin` trait：

```rust
impl BatteryPlugin for MyDevice {
    fn id(&self) -> &'static str { "my-device" }
    fn display_name(&self) -> &'static str { "我的设备" }
    fn kind(&self) -> Kind { Kind::Mouse }

    // 按 VID/PID/usage_page 认领设备
    fn matches(&self, colls: &[HidCollection]) -> bool { /* ... */ }

    // 只读查询一次电量
    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> { /* ... */ }

    // 协议没给充电位时，按连接方式推断
    fn charging(&self, colls: &[HidCollection]) -> Option<bool> { None }
}
```

**2. 在 `src/plugins/mod.rs` 的 `all()` 里加一行**：

```rust
pub fn all() -> Vec<Box<dyn BatteryPlugin>> {
    vec![Box::new(DareuA950), Box::new(VgnS99), Box::new(GameSirNova), Box::new(MyDevice)]
}
```

插件只允许**只读查询**，trait 不提供任何写设备的入口。

---

## 从源码构建

需要 Rust（MSVC 工具链）与 Windows SDK：

```powershell
cargo build --release
# 产物：target/release/WirelessMonitor.exe
```

打安装包需要 [Inno Setup 6](https://jrsoftware.org/isinfo.php)：

```powershell
iscc /DAppVersion=0.1.0 installer\WirelessMonitor.iss
# 产物：installer\Output\WirelessMonitor-0.1.0-x64-Setup.exe
```

`Cargo.toml` 的 release profile 已开体积优化
（`opt-level="s"`、`lto="fat"`、`codegen-units=1`、`panic="abort"`、`strip=true`）。

---

## 源码结构

```
src/
  main.rs            入口、窗口过程、轮询调度、低电量提醒、命令行
  plugin.rs          插件契约（BatteryPlugin trait）
  plugins/
    dareu_a950.rs    达尔优 A950 鼠标
    vgn_s99.rs       VGN S99 键盘
    gamesir_nova.rs  GameSir 超新星手柄
    mod.rs           插件注册表
  devices.rs         枚举 HID 集合 → 交给插件认领 → 查询
  hid.rs             CM_Get_Device_Interface_ListW 枚举 + HID 读写封装
  widget.rs          任务栏分层窗口挂件（GDI 抗锯齿绘制、实心闪电）
  tray.rs            托盘图标（回退显示）与气泡通知
  ui.rs              右键菜单
  store.rs           程序目录的本地配置与设备缓存
  settings.rs        开机自启（唯一的注册表写入）
  input_watch.rs     Raw Input 唤醒检测
build.rs             把图标与版本信息编进 exe
installer/           Inno Setup 脚本
examples/            三台设备的协议说明与最小读取脚本
res/app.ico          程序图标
```

---

## 资源占用

```
exe      274 KB
内存     Private 2.5 MB（真实占用）/ WorkingSet 7.8 MB（含 shell32、user32 等共享 DLL 页）
线程     9（全部 Wait，无轮询线程）
句柄     ~200（主要是 HID 接口句柄）
```

内存压到这个水平做的几件事：

- 删掉后台轮询线程，改为 UI 线程 1 秒心跳里查事件
- 用 `CM_Get_Device_Interface_ListW` 代替 `SetupApi` 枚举（不再加载 `setupapi.dll`，省 4.5 MB）
- 字形掩膜缓存（同一串 `100%` 只渲染一次）
- 每轮轮询结束后 `EmptyWorkingSet` 把临时缓冲还给系统

---

## 说明与边界

- 本项目的协议结论**全部来自对自己设备的只读抓包与静态分析**，
  不包含任何厂商的驱动二进制、安装包或反编译产物。
- 所有插件只发送查询命令，不改设备配置。
- 实现思路参考了同类的开源任务栏挂件项目（GPL-3.0），本仓库同样是 GPL-3.0。

## 许可

[GPL-3.0](LICENSE)
