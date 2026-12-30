# 无线设备电量（Wireless Monitor）

在 Windows 任务栏右下角显示无线鼠标、键盘、手柄的电量：

```
[鼠标图示] 100%   [键盘图示] 69%   [手柄图示] 93%
[鼠标图示] [闪电]  [键盘图示] [闪电]      ← 充电中：实心闪电代替百分比
```

（上图里的 `[鼠标图示]`、`[闪电]` 是程序内嵌的线性图标，不是 emoji。）

纯 Rust 双进程前后端分离架构，不装驱动、不开服务、不写系统目录：

- **常驻后台守护进程（`WirelessMonitor.exe`）**：用 Win32 读取设备电量并绘制任务栏挂件。
- **按需原生 GPUI 设置中心（`WirelessMonitorSettings.exe`）**：右键点击任务栏挂件即时拉起，关闭窗口后设置进程退出。支持按需动画、可拖拽偏移滑块、三级性能档位与浅深色主题。
- **左右键极简分工**：左键弹出极简快捷菜单（「打开设置中心 / 立即刷新 / 退出」），右键直达原生 GPUI 设置中心。

---

## 现在支持的设备

两类：**单型号插件**（设备有特有逻辑）与**家族插件**（ODM 公模，一份代码覆盖多个品牌）。

### 单型号插件

| 设备 | 识别特征 | 电量来源 | 充电来源 |
|---|---|---|---|
| 达尔优 A950 鼠标 | `260D:1074` / `260D:1084` | `0xFF02` feature 下行 + `0xFF01` input 上行，命令 `0x04` | 应答 `body[6]` |
| VGN S99 键盘（weisheng 家族） | `320F:5088`（2.4G）/ `320F:5055`（有线） | `0xFF1C:146` 输出报表，report id 4，命令 `26` | 按连接方式推断（该家族无充电位） |
| GameSir 超新星手柄 | `3537:103E`，`0xFFA0:1` | report id `0x07` → `0x06`，命令 `0x0A/0x01` | 固件值 `255` = 充电中 |

### 家族插件（ODM 公模，协议已内置待真机复测）

兼容现有协议的型号可通过 [外设插件接入指南](docs/外设插件接入.md) 添加，无需重新编译。

| 家族 | 协议 | 覆盖型号 |
|---|---|---|
| **Compx 17 字节** | `0xFF02` Feature + `0xFF01` Input，`0x55` 校验 | Scyrox、VXE、Pulsar、AJAZZ、红龙等 |
| **Sinowealth 65 字节** | 65B Feature，响应签名 `02 00 83` | Glorious、WLmouse、G-Wolves、LAMZU、雷神 |
| **Nordic 64 字节** | 64B Output，`0xA1` 校验 | CHAOS、仁魔、达摩鲨、唯硕 |

完整型号表与验证状态见 [docs/已支持设备清单.md](docs/已支持设备清单.md)。

### 通用兜底

| 设备 | 识别特征 | 电量来源 | 状态 |
|---|---|---|---|
| 蓝牙设备（通用） | `BTHENUM\` / `BTHLE\` 设备节点 | Windows 设备属性里的电量（BLE Battery Service `0x180F` / 经典蓝牙 HFP） | 系统读到即显示 |
| 标准 HID 电量（通用） | 未被上面插件认领的 HID 集合 | `0x06:0x20` / `0x85:0x65` / `0x85:0x66`，按 `LogicalMin..Max` 归一化 | 协议规范 |
| Xbox 手柄（通用） | XInput 槽位 0–3，插在手柄上的耳机单独一路 | `XInputGetBatteryInformation`，四档映射 5/25/60/100% | XInput 粗档 |

后两行是**通用兜底**，不针对具体型号：只要设备按标准方式上报电量就能显示，
不需要为它写驱动。蓝牙那层读的是 Windows 自己已经从 GATT / HFP 拿到的值
（就是「设置 → 蓝牙和设备」里那个百分比），所以耳机、真无线、BLE 鼠标键盘都能覆盖；
前提是系统已经读过一次电量（设备至少连接成功过一次）。

**手柄的上线/下线**：程序定期查询已识别的接收器。手柄离线时，任务栏隐藏手柄，设置中心保留上次读数。
**鼠标/键盘的休眠**：读不到时保留掉线前的电量，直到下次读成功。

---

## 安装

- **安装包**：在 Releases 下载 `WirelessMonitor-0.4.0-x64-Setup.exe`，按向导安装（默认按当前用户安装，无需管理员权限）。
- **绿色便携版**：下载 `WirelessMonitor-portable.zip`，将 `WirelessMonitor.exe` 与 `WirelessMonitorSettings.exe` 解压至同一目录，双击 `WirelessMonitor.exe` 即可运行。
- **交互**：左键任务栏电量挂件弹出极简快捷菜单；右键直接打开原生 GPUI 设置中心（含开机自启、外观样式、位置滑块、性能档位）。

卸载：左键 → 退出，删掉程序目录及 `WirelessMonitor.cfg` 即可（安装包版可在系统「应用和功能」中一键卸载）。

---

## 界面与操作

**任务栏文字条**：贴在通知区域（托盘）左侧，随系统深浅色与 DPI 自动适配。
一台设备都没找到时任务栏上什么都不显示（不画占位条），只留一个托盘图标，
左键打开快捷菜单，右键打开设置中心。竖排任务栏使用托盘图标。

**电量样式**有三种，在设置中心的「设备」或「外观」页切换，选择写进配置文件：

```
文字条      [鼠标图标] 74%        图标 + 百分比数字
圆环        (◯ 包住图标)           圆环按电量顺时针填充
点阵刻度    (12 道放射刻度)        仪表盘式，缺口朝下
```

圆环与点阵都把设备图标包在中间，**不再重复显示百分比数字** ——
刻度本身就是读数。需要精确百分比时把鼠标悬停在挂件上，
tooltip 里仍然写着每台设备的具体数值。

低电量时环/刻度转**红**，充电时转**绿**并在环内右下叠一个小闪电角标。
充电的颜色优先于低电量 —— 正在充电时电量低是暂时的，
用红色警示会误导用户，而「在充电」这个状态更需要一眼看出来。

两种样式对充电的处理略有不同：

* **圆环**：弧按真实电量填充，只是颜色转绿，不再留底部缺口
  （缺口会占掉本就很短的弧，看着像环断了）；
* **点阵**：充电时**全部 12 格都变绿** —— 12 格太少，
  低电量时只亮 1 格就无法用颜色传达「在充电」。

唯一会额外出现字符的情况是**完全没读到电量**：那时环是空的，
和 0% 长得一模一样，所以补一个 `?` 把两者区分开。

环与刻度的几何由内置的 SDF 光栅化器现场渲染（和图标同一套），任意 DPI 都锐利；
结果按「样式 + 边长 + 电量」缓存，重绘只做 alpha 混合，不做动画，
所以空闲 CPU 占用仍然是 0。

**图标形状**按设备类型区分：鼠标、键盘、手柄各有专用图形；耳机再分
头戴式、入耳式/真无线（名字里带 buds / airpods / TWS / 真无线 / 入耳）、
带麦克风的耳麦（headset / 耳麦 / Arctis / Cloud / 黑鲨……），音箱单独一个。

图标不是字体字形，而是内嵌的**线性图标**（取自 [Lucide](https://lucide.dev)
官方图标库，ISC 许可，24×24 网格、统一 2px 描边），
由内置的有符号距离场（SDF）光栅化器现场渲染：

* 任意 DPI 都锐利，线宽恒定，不会像字体字形那样在小尺寸下发糊或粘连；
* 只用自己描边，不依赖系统字体，旧版 Windows 上不会出现方框；
* 光栅化结果按「形状 + 边长」缓存，重绘只做 alpha 混合。

内嵌的是 `crates/wmon-daemon/src/render.rs` 里的几何数据，不是整个图标库 ——
只保留本程序用到的 9 个，体积 20 KB 左右。

名字里能认出的型号系列（节选，表在 `crates/wmon-core/src/names.rs`，加一行就能扩充）：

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

在「设备」页点击「图标」可以查看插件 ID、切换图标或移除设备缓存。选择「自动」可恢复图标推断。设备开关控制任务栏可见性。隐藏设备后，后台仍会读取电量。

「外观」页控制位置、主题和显示数量。「性能」页列出每个档位实际使用的轮询间隔。设置中心启动时读取 Windows 的动画效果开关。关闭系统动画后，切换页面和调整控件会直接显示最终状态。

**低电量提醒**：电量掉到 `≤30%`、`≤20%`、`≤10%` 时各弹一次 Windows 原生气泡通知，共三次。
充电中不提醒；充过电电量回升后自动重置，下次没电重新提醒三轮。

---

## 电量读取的机制

**轮询节奏**

| 档位 | 活跃厂商设备 | 充电中 | 已知蓝牙设备 | 手柄接收器 |
|---|---:|---:|---:|---:|
| 极省电 | 900 秒 | 120 秒 | 30 秒 | 30 秒 |
| 智能平衡 | 60 秒 | 20 秒 | 10 秒 | 15 秒 |
| 实时电竞 | 15 秒 | 10 秒 | 5 秒 | 8 秒 |

后台每 2 秒判断是否到期。全量扫描默认每 15 分钟执行一次。设为「仅事件」会关闭定期全量扫描，保留上表的分类轮询。接口路径未变时，分类轮询复用已选定的 HID 端点。

**休眠与唤醒**

无线设备休眠后不响应查询。这里不用「无脑重试」（既唤不醒设备又拖慢轮询），而是：

1. HID 接口插拔时，由 Windows 通知后台的仅消息窗口。程序合并短时间内的重复通知后刷新。
2. 如果接收器还在、设备上次查询处于休眠或读不到电量，则只订阅对应类别的 Raw Input。已有缓存电量不影响唤醒补读。
3. 移动或点击鼠标、按下键盘后，程序约 140 毫秒后补读对应设备。若还未读到，后续输入的补读限频为每秒一次；读到后解除订阅。

已知在线设备不监听输入。部分接收器不会报告无线设备自身的状态变化；程序要等一次电量查询发现休眠，才知道应订阅哪类输入。

**蓝牙的连接与断开**

蓝牙耳机连上/断开时，不一定产生 HID 接口事件（音频通道与 HID 无关），
所以只监听 HID 通知会出现「连上了半天不出图标」。现在的做法是两条腿：

1. **事件驱动**：同时向系统注册 `GUID_DEVINTERFACE_HID`、
   `GUID_BTHPORT_DEVICE_INTERFACE`、`GUID_BLUETOOTHLE_DEVICE_INTERFACE`
   三类接口通知，并监听 `DBT_DEVNODES_CHANGED` 广播；
2. **周期检查**按档位读取 Windows 缓存的连接状态和电量属性。没有已知蓝牙设备时，探测间隔至少为 20 秒。

---

## 本地存储

设置与设备缓存全部写在**程序所在目录**的 `WirelessMonitor.cfg`，纯文本，可手工编辑：

```
anchor=0
h_offset=8
v_offset=0
interval=15
max_shown=5
gauge=1
device=dareu-a950	2.4G Wireless Receiver	0	100	0	1	1794969618
device=vgn-weisheng	VGN S99 2.4G Dongle	1	69	0	1	1794969618
device=gamesir-nova	GameSir-Dongle	2	93	0	1	1794969618
```

以上是兼容的旧格式。字段依次为插件 ID、设备名、类别、上次电量、充电状态、是否显示、上次读取时间。当前版本还会写入图标、在线状态、逻辑键和连接方式。

程序目录不可写时（比如装进 `Program Files`）会自动改写到
`%LOCALAPPDATA%\WirelessMonitor\WirelessMonitor.cfg`，下次启动优先读取那个位置。

**唯一写注册表的地方**是「开机自动启动」—— 必须登记 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，这是 Windows 规定的机制，没有替代方案。

---

## 命令行

在程序目录打开 PowerShell。程序使用 Windows 图形子系统，通过管道可以等待输出。

```powershell
.\WirelessMonitor.exe --list | Out-String      # 读取当前设备和电量
.\WirelessMonitor.exe --dump | Out-String      # 枚举 HID 集合和报文长度
.\WirelessMonitor.exe --plugins | Out-String   # 检查注册表和外部插件
.\WirelessMonitor.exe --quit                  # 退出已运行的后台
```

## 加一台新设备

先执行 `--list` 检查蓝牙、标准 HID 和 XInput 读数。兼容内置协议的型号可放入程序旁的 `plugins/*.wmon`。执行 `--plugins` 检查冲突，再点「立即刷新」加载。详见[外设插件接入指南](docs/外设插件接入.md)。

## 源码结构

| 模块 | 职责 |
|---|---|
| `crates/wmon-core/src` | 设备模型、显示规则、配置与 IPC 协议 |
| `crates/wmon-daemon/src/plugins` | 内置型号表、外部描述文件解析、冲突检查 |
| `crates/wmon-daemon/src/proto.rs` | 协议端点、查询流程与编解码 |
| `crates/wmon-daemon/src/hid.rs` | HID 枚举、事务与标准电量字段 |
| `crates/wmon-daemon/src/discovery.rs` | 通道合并、蓝牙和 XInput、标准 HID 兜底 |
| `crates/wmon-daemon/src/poller.rs` | 后台轮询与请求合并 |
| `crates/wmon-settings/src` | GPUI 设置中心、主题、矢量绘制与 IPC 客户端 |

## 构建

安装 Rust MSVC 工具链和 Windows SDK。仓库使用 Cargo 工作区。

```powershell
cargo build --workspace --release --locked
cargo test --workspace --release --locked
cargo clippy --workspace --release --locked --all-targets -- -D warnings
```

将输出目录中的 `WirelessMonitor.exe` 和 `WirelessMonitorSettings.exe` 放在同一目录。默认输出目录为 `target/release`。使用自定义 Cargo 目录时，可通过 `cargo metadata --no-deps --format-version 1` 查看 `target_directory`。

## 资源占用

后台用工作线程执行设备查询。厂商轮询覆盖同批次的手柄和唤醒请求。拖动偏移滑块时实时定位，停止拖动 250 毫秒后保存配置。正常退出时再次保存。

设置中心通过管道接收最新快照。GPUI 仅在动画进行时请求后续帧。充电标识保持静态。关闭设置窗口后，后台继续独立运行。

---

## 协议资料

`ex/` 下保留了完整的逆向资料，所有实现都以这些文档与真机报文为依据：

- [`ex/dareu_a950_re/docs/protocol.md`](ex/dareu_a950_re/docs/protocol.md)：A950 帧格式、EEPROM 布局
- [`ex/dareu_a950_re/evidence/readonly-probe.log`](ex/dareu_a950_re/evidence/readonly-probe.log)：A950 真机只读日志
- [`ex/vgn/docs/15_实测复盘_weisheng_踩坑与勘误.md`](ex/vgn/docs/15_实测复盘_weisheng_踩坑与勘误.md)：S99 电量读取的坑与修正
- [`ex/GameSir_C3_Reverse/docs/02_battery.md`](ex/GameSir_C3_Reverse/docs/02_battery.md)：超新星手柄电量读取（载荷解析、字段语义、充电状态）
- [`ex/GameSir_C3_Reverse/docs/06_command_reference.md`](ex/GameSir_C3_Reverse/docs/06_command_reference.md)：手柄全部指令与载荷布局
- [`ex/GameSir_C3_Reverse/evidence/10_reference_frames.txt`](ex/GameSir_C3_Reverse/evidence/10_reference_frames.txt)：手柄标准报文黄金向量

## 参考

任务栏挂件的定位与绘制思路来自原 C++ 项目
[`Wireless-Device-Battery-Monitor`](ex/Wireless-Device-Battery-Monitor/README.md)。
本项目用 Rust 实现设备查询、任务栏挂件与设置中心。

## 许可

原项目为 GPL-3.0。本项目沿用同一许可。
