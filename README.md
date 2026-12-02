# 无线设备电量（Wireless Monitor）

在 Windows 任务栏右下角显示无线鼠标、键盘、手柄的电量：

```
[鼠标图示] 100%   [键盘图示] 69%   [手柄图示] 93%
[鼠标图示] [闪电]  [键盘图示] [闪电]      ← 充电中：实心闪电代替百分比
```

（上图里的 `[鼠标图示]`、`[闪电]` 是程序内嵌的线性图标，不是 emoji。）

纯 Rust + Win32，单文件 exe，不装驱动、不开服务、不写系统目录。内存测量见「资源占用」。

---

## 现在支持的设备

| 设备 | 识别特征 | 电量来源 | 充电来源 | 状态 |
|---|---|---|---|---|
| 达尔优 A950 鼠标 | `260D:1074` / `260D:1084` | `0xFF02` feature 下行 + `0xFF01` input 上行，命令 `0x04` | 应答 `body[6]` | 真机验证 |
| VGN S99 键盘（weisheng 家族） | `320F:5088`（2.4G）/ `320F:5055`（有线） | `0xFF1C:146` 输出报表，report id 4，命令 `26` | 按连接方式推断（该家族无充电位） | 真机验证 |
| GameSir 超新星手柄 | `3537:103E`，`0xFFA0:1` | report id `0x07` → `0x06`，命令 `0x0A/0x01` | 固件值 `255` = 充电中 | 真机验证 |
| 蓝牙设备（通用） | `BTHENUM\` / `BTHLE\` 设备节点 | Windows 设备属性里的电量（BLE Battery Service `0x180F` / 经典蓝牙 HFP） | 属性里没有充电位 | 系统读到即显示 |
| 标准 HID 电量（通用） | 未被上面插件认领的 HID 集合 | `0x06:0x20` / `0x85:0x65` / `0x85:0x66`，按 `LogicalMin..Max` 归一化 | 无 | 协议规范 |
| Xbox 手柄（通用） | XInput 槽位 0–3，插在手柄上的耳机单独一路 | `XInputGetBatteryInformation`，四档映射 5/25/60/100% | 无 | XInput 粗档 |

后两行是**通用兜底**，不针对具体型号：只要设备按标准方式上报电量就能显示，
不需要为它写驱动。蓝牙那层读的是 Windows 自己已经从 GATT / HFP 拿到的值
（就是「设置 → 蓝牙和设备」里那个百分比），所以耳机、真无线、BLE 鼠标键盘都能覆盖；
前提是系统已经读过一次电量（设备至少连接成功过一次）。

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
一台设备都没找到时任务栏上什么都不显示（不画占位条），只留一个托盘图标，
右键那个图标照样能打开菜单（立即刷新 / 开机自启 / 退出）；在菜单里把设备全部
取消勾选才是真正的「隐藏」。任务栏竖排（左右停靠）时挂件自动退回托盘图标模式。

**图标形状**按设备类型区分：鼠标、键盘、手柄各有专用图形；耳机再分
头戴式、入耳式/真无线（名字里带 buds / airpods / TWS / 真无线 / 入耳）、
带麦克风的耳麦（headset / 耳麦 / Arctis / Cloud / 黑鲨……），音箱单独一个。

图标不是字体字形，而是内嵌的**线性图标**（取自 [Lucide](https://lucide.dev)
官方图标库，ISC 许可，24×24 网格、统一 2px 描边），
由内置的有符号距离场（SDF）光栅化器现场渲染：

* 任意 DPI 都锐利，线宽恒定，不会像字体字形那样在小尺寸下发糊或粘连；
* 只用自己描边，不依赖系统字体，旧版 Windows 上不会出现方框；
* 光栅化结果按「形状 + 边长」缓存，重绘只做 alpha 混合。

内嵌的是 `src/icons.rs` 里的几何数据，不是整个图标库 ——
只保留本程序用到的 9 个，体积 20 KB 左右。

名字里能认出的型号系列（节选，表在 `src/names.rs`，加一行就能扩充）：

| 类型 | 认得出的特征 |
|---|---|
| 头戴 | `WH-`、`MDR-`、`Momentum`、`ACCENTUM`、`AirPods Max`、`Beats Studio/Solo`、`PX7/PX8`、`Major`、`Beoplay H*`、`OpenRun/OpenFit/OpenComm`（骨传导/开放式）、`W820NB`、`SonoFlow`、`Life Q`、`Space Q`、`Zone 3` |
| 入耳 / 真无线 | `WF-`、`WI-`、`LinkBuds`、`FreeBuds/FreeClip/FreeArc`、`Galaxy Buds`、`Pixel Buds`、`AirPods`、`Redmi/Xiaomi Buds`、`Enco`、`NeoBuds/LolliPods/EvoBuds/JoyBuds`、`ComfoBuds/PistonBuds/ColorBuds`、`Liberty`、`Bowie`、`QCY`、`SoundPEATS`、`Jabra Elite`、`Beoplay EX/E8`、`Pi5/Pi7/Pi8`、`QuietComfort Earbuds`、`Momentum True Wireless`、`GameBuds` |
| 耳麦（带麦克风） | `Arctis`、`Cloud`、`Kraken`、`BlackShark`、`Barracuda`、`Virtuoso`、`Void`、`HS65/70/80`、`G733/G535/G Pro`、`Astro A40/A50`、`JBL Quantum`、`INZONE H`、`ROG Delta`、`Stealth`、`MMX`、`Maxwell`、`Evolve/Voyager/Blackwire`、`西伯利亚/硕美科/HECATE` |
| 音箱 | `SoundLink`、`Flip/Charge/Go/Xtreme/Boombox/PartyBox`、`Emberton/Willen/Stanmore/Acton/Kilburn`、`Beosound/Beolit`、`SRS-`、`HT-A/HT-S`、`HomePod`、`Sonos/Roam/Era`、`小爱/小度/天猫精灵`、`R1000/R1700/S3000` |
| 国产 HiFi | 水月雨/Moondrop、弱水时砂/ROSESELSA（`EarFree`、`OpenFree`）、兴戈/SIMGOT、天使吉米/Tanchjim、达音科/DUNU、铄耳、阿思翠、锦瑟香也/TFZ、凯音? 山灵/飞傲/海贝、KZ、TRN、CCA、唐族/TANGZU、威泽、竹林鸟、原道；HiFiMan、Meze 默认头戴 |
| 中文通用词 | 头戴、包耳、入耳、真无线、耳夹、耳麦、游戏耳机、电竞、音箱、音响、回音壁、骨传导、开放式 |

最后还有一层**品牌兜底**：型号看不出佩戴形态时（比如只报 `Moondrop`），按这家最主流的产品给默认形状；
蓝牙解码耳放这类「有电量但不是耳机」的设备（`BTR5` 等）明确排除，不会硬套耳机图标。
同一品牌既做音箱又做耳机的（飞利浦、雅马哈）不放在品牌兜底里，避免把音箱画成耳机。

匹配规则：含空格/连字符/中文的特征按子串比（`wh-`、`jbl flip`、`头戴`），
4 个字符以内的英文按整词比（`buds` 不会命中 `freebuds` 以外的词，`ear` 不会命中 `gear`），
更长的英文按词内子串比（能命中 `FreeBuds` 这种连写）。

判断不准（比如厂商把耳机叫成 `Wireless Receiver`）时，右键菜单 → **设备图标** →
选中那台设备 → 挑一个形状即可；选「自动」恢复按名字判断。选择立即生效并写进
`WirelessMonitor.cfg` 的设备行最后一个字段，重装 / 换版本都不丢。

**右键菜单**（点文字条弹出）：

```
鼠标 2.4G Wireless Receiver：100% · 2.4G 接收器    ← 顶部：当前接入的设备
键盘 VGN S99 2.4G Dongle：69% · 2.4G 接收器
─────────────────────────────────
✓ 鼠标 2.4G Wireless Receiver：100%     ← 点一行 = 显示/隐藏这台设备
✓ 键盘 VGN S99 2.4G Dongle：69%
─────────────────────────────────
  显示位置 ▸     右下角（通知区域左侧）/ 任务栏最左端 / 水平居中
  刷新间隔 ▸     关闭 / 5 分钟 / 10 分钟 / 15 分钟 / 30 分钟 / 1 小时 / 2 小时
  显示数量 ▸     只显示 1 台 / 最多 2 台 / … / 最多 5 台（上限）/ 全部显示
  设备图标 ▸     每台设备一项 ▸ 自动 / 鼠标 / 键盘 / 手柄 / 头戴耳机 / 入耳式 / 耳麦 / 音箱 / 蓝牙 / 其它
─────────────────────────────────
  立即刷新
  开机自动启动
─────────────────────────────────
  退出
```

**顶部是「活名单」**：当前接入几台就列几行，插上手柄就出现、拔掉就消失；
一台都没接入时这整块（含分隔线）不画。打开菜单前会先刷新一次，
所以看到的就是此刻的真实情况。

**下面才是持久条目**：包含所有见过的设备（含已断开过的），每行带勾选开关。

勾选状态立即生效并写盘，不用等下一轮轮询。全部取消勾选时文字条整体隐藏。

**显示数量**最多 5 台（任务栏空间有限）。超出上限的设备不会画出来，
但仍然读电量、仍然列在右键菜单里 —— 临时调小不会丢设备，调回来立刻恢复。

**低电量提醒**：电量掉到 `≤30%`、`≤20%`、`≤10%` 时各弹一次 Windows 原生气泡通知，共三次。
充电中不提醒；充过电电量回升后自动重置，下次没电重新提醒三轮。

---

## 电量读取的机制

**轮询节奏**

| 设备 | 频率 | 说明 |
|---|---|---|
| 鼠标 / 键盘 | 15 分钟（可调） | 电量变化很慢，没必要频繁打扰设备 |
| 手柄 | 15 秒 | 需要及时发现开关机 |

USB 接收器保持在线时，手柄开关机不会触发 USB 插拔通知。程序每 15 秒继续向已识别的接收器查询手柄状态。短周期探测复用 HID 接口详情，只有接口路径列表变化时才重新枚举详情。

**休眠与唤醒**

无线设备休眠后不响应查询。这里不用「无脑重试」（既唤不醒设备又拖慢轮询），而是：

1. HID 接口插拔时，由 Windows 通知后台的仅消息窗口。程序合并短时间内的重复通知后刷新。
2. 如果接收器还在、设备上次查询处于休眠或读不到电量，则只订阅对应类别的 Raw Input。已有缓存电量不影响唤醒补读。
3. 移动或点击鼠标、按下键盘后，程序约 120 毫秒后补读对应设备。若还未读到，后续输入的补读限频为每秒一次；读到后解除订阅。

已知在线设备不监听输入。部分接收器不会报告无线设备自身的状态变化；程序要等一次电量查询发现休眠，才知道应订阅哪类输入。

**蓝牙的连接与断开**

蓝牙耳机连上/断开时，不一定产生 HID 接口事件（音频通道与 HID 无关），
所以只监听 HID 通知会出现「连上了半天不出图标」。现在的做法是两条腿：

1. **事件驱动**：同时向系统注册 `GUID_DEVINTERFACE_HID`、
   `GUID_BTHPORT_DEVICE_INTERFACE`、`GUID_BLUETOOTHLE_DEVICE_INTERFACE`
   三类接口通知，并监听 `DBT_DEVNODES_CHANGED` 广播；
2. **快探测兜底**：每 5 秒只扫一遍蓝牙设备树（`CM_Get_Device_ID_ListW`
   按枚举器前缀过滤，不扫全机设备），读 `DEVPKEY_Device_IsConnected` 与电量属性。

这一步不发任何包、不会唤醒耳机，实测 **4 ms**，每 5 秒跑一次可以忽略。
蓝牙设备一旦不在「已连接」列表里就立即从任务栏撤掉（对应「断开后图标要消失」），
重新连上则 5 秒内出现。

`WirelessMonitor.exe --bt-online` 可以直接看这一步当前返回了什么。

---

## 本地存储

设置与设备缓存全部写在**程序所在目录**的 `WirelessMonitor.cfg`，纯文本，可手工编辑：

```
anchor=0
h_offset=8
v_offset=0
interval=15
max_shown=5
device=dareu-a950	2.4G Wireless Receiver	0	100	0	1	1794969618
device=vgn-weisheng	VGN S99 2.4G Dongle	1	69	0	1	1794969618
device=gamesir-nova	GameSir-Dongle	2	93	0	1	1794969618
```

字段依次是：插件 id、设备名、类别（0=鼠标 1=键盘 2=手柄）、上次电量、是否充电、是否显示、最后读取时间。

程序目录不可写时（比如装进 `Program Files`）会自动改写到
`%LOCALAPPDATA%\WirelessMonitor\WirelessMonitor.cfg`，下次启动优先读取那个位置。

**唯一写注册表的地方**是「开机自动启动」—— 必须登记 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，这是 Windows 规定的机制，没有替代方案。

---

## 命令行

```powershell
WirelessMonitor.exe            # 启动（默认）
WirelessMonitor.exe --list     # 打印当前读到的设备与电量，然后退出
WirelessMonitor.exe --raw      # 打印每台设备的原始应答帧（排错用）
WirelessMonitor.exe --bt       # 打印蓝牙设备节点、电量属性，以及识别出的图标（排错用）
WirelessMonitor.exe --bt-online # 只打印**已连接**的蓝牙设备（5 秒快探测的实际返回）
WirelessMonitor.exe --std      # 逐个 HID 集合试读标准电量字段（判断要不要写驱动）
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

先跑一次 `--std`：如果这台设备已经有「标准电量」值，那它根本不用写插件，
兜底层会自动显示；`--bt` 同理，蓝牙设备先看电量属性在不在。

要写插件时：插件是编译期注册的，加设备 = 两步：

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
  devices.rs         枚举 HID 集合 → 交给插件认领 → 查询 → 合入兜底结果
  fallback.rs        通用兜底来源的契约（蓝牙 / 标准 HID）
  bt.rs              蓝牙设备电量（设备属性，BLE Battery Service / HFP）
  hid_battery.rs     标准 HID 电量字段（0x06:0x20 等）
  xbox.rs            Xbox 手柄电量（XInput，四档）
  names.rs           设备名 → 类型/图标的品牌型号特征表
icons.rs           内嵌线性图标（Lucide）与 SDF 光栅化器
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

在同一台 Windows 机器上，以相同的初始配置运行优化前后的 Release 对照实例。每个版本启动两次，空闲 5 秒和 20 秒分别采样：

| 指标 | 优化前 | 优化后 |
| --- | ---: | ---: |
| Private Bytes（进程私有提交内存） | 2.59–2.66 MiB | 2.51–2.57 MiB |
| Working Set（驻留页，包含共享页） | 7.75–7.86 MiB | 15.09–15.64 MiB |

旧版主动调用 `EmptyWorkingSet` 驱逐驻留页，并不释放私有内存。新版不再强制驱逐这些页，因此两版的 Working Set 不能直接用来判断私有内存变化。

本应用没有文本输入框，在创建窗口前禁用本进程的输入法支持，不改动系统输入法设置。设备轮询仍在 UI 线程上执行；HID 分组不再复制设备路径，单插件轮询不再查询其他设备名称。Raw Input 保留鼠标和键盘活动检测，每条消息最多读取一次数据。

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
