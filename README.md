# 无线设备电量（Wireless Monitor）

在 Windows 任务栏右下角显示无线鼠标、键盘、手柄的电量：

```
🖱 100%   ⌨ 69%   🎮 93%
🖱 ⚡     ⌨ ⚡              ← 充电中：实心闪电代替百分比
```

纯 Rust + Win32，单文件 exe（273 KB），常驻内存约 2.5 MB，不装驱动、不开服务、不写系统目录。

---

## 现在支持的设备

| 设备 | 识别特征 | 电量来源 | 充电来源 | 状态 |
|---|---|---|---|---|
| 达尔优 A950 鼠标 | `260D:1074` / `260D:1084` | `0xFF02` feature 下行 + `0xFF01` input 上行，命令 `0x04` | 应答 `body[6]` | 真机验证 |
| VGN S99 键盘（weisheng 家族） | `320F:5088`（2.4G）/ `320F:5055`（有线） | `0xFF1C:146` 输出报表，report id 4，命令 `26` | 按连接方式推断（该家族无充电位） | 真机验证 |
| GameSir 超新星手柄 | `3537:103E`，`0xFFA0:1` | report id `0x07` → `0x06`，命令 `0x0A/0x01` | 固件值 `255` = 充电中 | 真机验证 |

**手柄的上线/下线**：手柄关机时它的 HID 集合会整个从系统枚举里消失，插件 15 秒探测一次，读到即显示、读不到立即撤下（不保留缓存残影）。
**鼠标/键盘的休眠**：读不到时保留掉线前的电量，直到下次读成功。

---

## 安装

1. 把 `WirelessMonitor.exe` 放到任意目录（例如 `D:\Tools\WirelessMonitor\`）
2. 双击运行，任务栏右下角就会出现电量
3. 右键点它 → **开机自动启动**，勾上即可

卸载：右键 → 退出，删掉 exe 与同目录的 `WirelessMonitor.cfg` 即可。
如果勾过开机自启，退出前先取消勾选（或在*设置 → 应用 → 启动*里关掉）。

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

| 设备 | 频率 | 说明 |
|---|---|---|
| 鼠标 / 键盘 | 15 分钟（可调） | 电量变化很慢，没必要频繁打扰设备 |
| 手柄 | 15 秒 | 需要及时发现开关机 |

**休眠与唤醒**

无线设备休眠后不响应查询。这里不用「无脑重试」（既唤不醒设备又拖慢轮询），而是：

1. 注册 Raw Input（`RIDEV_INPUTSINK`，后台也能收到）
2. 鼠标按键 → 记录「鼠标有动作」；键盘按键 → 记录「键盘有动作」
3. 每 1 秒检查：哪台设备电量还是 `?`，且对应类别有动作，就**立即单独读它一次**

所以你休眠中的鼠标按一下左键、键盘按任意键，电量是秒出的。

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
device=gamesir-nova	GameSir-Dongle	2	93	0	1	1794969618
```

字段依次是：插件 id、设备名、类别（0=鼠标 1=键盘 2=手柄）、上次电量、是否充电、是否显示、最后读取时间。

**唯一写注册表的地方**是「开机自动启动」—— 必须登记 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，这是 Windows 规定的机制，没有替代方案。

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
$env:WIRELESS_MONITOR_FAKE_CHARGE="1"   # 强制所有设备显示充电状态
$env:WIRELESS_MONITOR_LOG="$env:TEMP\wm.log"  # 输出运行日志
```

---

## 加一台新设备

插件是编译期注册的，加设备 = 两步：

1. 在 `src/plugins/` 建一个文件，实现 `BatteryPlugin` trait：

```rust
impl BatteryPlugin for MyDevice {
    fn id(&self) -> &'static str { "my-device" }
    fn display_name(&self) -> &'static str { "我的设备" }
    fn kind(&self) -> Kind { Kind::Mouse }
    fn matches(&self, colls: &[HidCollection]) -> bool { /* 按 VID/PID/usage 认领 */ }
    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> { /* 只读查询一次 */ }
    fn charging(&self, colls: &[HidCollection]) -> Option<bool> { /* 协议没给就推断 */ }
}
```

2. 在 `src/plugins/mod.rs` 的 `all()` 里加一行 `Box::new(MyDevice)`。

插件只允许**只读查询**，trait 不提供任何写设备的入口。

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
res/app.ico          程序图标
```

## 构建

需要 Rust（MSVC 工具链）：

```powershell
cargo build --release
```

产物在 `target/release/WirelessMonitor.exe`。

`Cargo.toml` 的 release profile 已经开了体积优化（`opt-level="s"`、`lto="fat"`、`codegen-units=1`、`panic="abort"`、`strip=true`）。

---

## 资源占用

```
exe      273 KB
内存     Private 2.5 MB（真实占用）/ WorkingSet 7.8 MB（含 shell32、user32 等共享 DLL 页）
线程     9（全部 Wait，无轮询线程）
句柄     ~200（主要是 HID 接口句柄）
模块     36
```

内存压到这个水平做的几件事：

- 删掉后台轮询线程，改为 UI 线程 1 秒心跳里查事件
- 用 `CM_Get_Device_Interface_ListW` 代替 `SetupApi` 枚举（不再加载 `setupapi.dll`，省 4.5 MB）
- 字形掩膜缓存（同一串 `100%` 只渲染一次）
- 每轮轮询结束后 `EmptyWorkingSet` 把临时缓冲还给系统

---

## 协议资料

`ex/` 下保留了完整的逆向资料，所有实现都以这些文档与真机报文为依据：

- [`ex/dareu_a950_re/docs/protocol.md`](ex/dareu_a950_re/docs/protocol.md)：A950 帧格式、EEPROM 布局
- [`ex/dareu_a950_re/evidence/readonly-probe.log`](ex/dareu_a950_re/evidence/readonly-probe.log)：A950 真机只读日志
- [`ex/vgn/docs/15_实测复盘_weisheng_踩坑与勘误.md`](ex/vgn/docs/15_实测复盘_weisheng_踩坑与勘误.md)：S99 电量读取的坑与修正
- [`ex/GameSir_C3_Reverse/supernova/docs/03_frame_format.md`](ex/GameSir_C3_Reverse/supernova/docs/03_frame_format.md)：超新星手柄帧格式与电量偏移
- [`ex/GameSir_C3_Reverse/supernova/evidence/17_verified_traffic.md`](ex/GameSir_C3_Reverse/supernova/evidence/17_verified_traffic.md)：手柄真机报文全套

## 参考

任务栏挂件的定位与绘制思路来自原 C++ 项目
[`Wireless-Device-Battery-Monitor`](Wireless-Device-Battery-Monitor/README.md)。
本项目把它重写为 Rust，删掉了全部用不到的厂商适配（原项目 25 个驱动），
只保留插件化的读取框架与这三台设备。

## 许可

原项目为 GPL-3.0。本项目沿用同一许可。
