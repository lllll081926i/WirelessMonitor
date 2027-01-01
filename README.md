# 无线设备电量（Wireless Monitor）

一款为 Windows 打造的轻量级无线外设电量监控工具，在任务栏直接显示无线鼠标、键盘、手柄、耳机与音箱的实时电量。

纯 Rust 双进程前后端分离架构，**不装驱动、不启系统服务、不写系统目录**：

- **后台守护进程（`WirelessMonitor.exe`）**：纯 Win32/Rust，约 **736 KB**、常驻仅 **~3–4 MB 内存**、**0 GPU 占用**；负责设备发现、协议查询、休眠唤醒与任务栏多屏绘制。
- **原生 GPUI 设置中心（`WirelessMonitorSettings.exe`）**：GPU 加速原生界面，按需拉起，**关闭窗口即退出进程、零后台驻留**；支持 6 套标志性风格预览、实时偏移滑块、电量历史曲线、设备管理与浅/深双主题。
- **极简左右键交互**：左键任务栏挂件弹出精简菜单（打开设置中心 / 立即刷新 / 退出）；右键直达设置中心。

---

## 界面预览

### 设备总览与实时任务栏预览

支持任务栏效果实时预览、单设备开关、展开「管理」查看 **24h / 7d 电量趋势曲线与续航估算**、自定义设备别名、单设备独立低电量阈值与图标覆盖。

<p align="center">
  <img src="docs/images/page-devices.png" alt="设备页面" width="880" />
</p>

### 六套标志性风格（浅色 / 深色自适应）

内置 **棱镜折射（Optical Glass）**、**液态玻璃（Apple）**、**表现波浪（Google M3）**、**点阵矩阵（Nothing）**、**云母流光（Fluent 2）**、**精密轨道（Linear）** 6 套环形风格，外加紧凑 **文字条** 模式；常态静止省电，充电时呈现对应风格动态效（液态玻璃与表现波浪常态采用高对比黑/白外环，充电即时点亮绿色，低电切换红色）。

| 浅色模式 | 深色模式 |
| :---: | :---: |
| <img src="docs/images/page-styles-light.png" alt="风格页面（浅色）" width="440" /> | <img src="docs/images/page-styles-dark.png" alt="风格页面（深色）" width="440" /> |

<details>
<summary>展开查看：6 套风格 × 9 种设备形态 × 浅/深任务栏（常态与充电态真实渲染对比）</summary>

<p align="center">
  <img src="docs/images/styles-matrix.png" alt="6 套风格与 9 种设备形态任务栏像素矩阵" width="820" />
</p>

</details>

### 外观、性能与关于

| 外观与多显示器任务栏 | 性能调度、提醒与历史 | 关于与诊断 |
| :---: | :---: | :---: |
| <img src="docs/images/page-appearance.png" alt="外观页面" width="300" /> | <img src="docs/images/page-performance.png" alt="性能页面" width="300" /> | <img src="docs/images/page-about.png" alt="关于页面" width="300" /> |

- **外观**：支持任务栏主题（跟随系统 / 浅色 / 深色）、停靠位置（右下角 / 最左端 / 居中）、**多显示器副屏任务栏同步镜像**、低电量阈值、最多显示数量及水平/垂直位置实时滑块微调。
- **性能**：提供 **极省电 / 智能平衡 / 实时电竞** 三档调度，支持离电自动省电、刷新周期、低电量分阶段气泡提醒、**充满电提醒**、**未知设备自动识别（可选）**、**本地电量历史** 与开机自启。
- **关于**：实时展示守护进程内存、最近轮询耗时、当前档位与版本号，支持一键 **导出诊断报告** 与清空本地历史。

---

## 支持的设备

采用 **「旗舰直连 + 蓝牙耳机 RFCOMM + ODM 家族协议 + 通用系统兜底 + 外部插件扩展」** 五层架构，开箱覆盖上百款无线外设：

### 1. 旗舰品牌直连驱动

| 品牌 / 平台 | 协议机制 | 覆盖设备示例 |
|---|---|---|
| **Logitech 罗技** | HID++ 1.0 / 2.0（含 Unifying / Bolt 接收器多槽位 & 电压映射） | G Pro X Superlight、MX Master / Anywhere、G304/G305/G502/G915 等 |
| **Razer 雷蛇** | 90 字节 Feature 报告 + HyperSpeed 多槽位 | Viper V2/V3、DeathAdder V3、Basilisk、BlackWidow、Barracuda 等 |
| **PlayStation** | DualSense / DualShock 4（USB & 蓝牙报告解码） | PS5 DualSense / Edge、PS4 DualShock 4 |
| **Xbox 手柄** | Windows `Windows.Gaming.Input`（精确 1% 电量）+ XInput 兜底 | Xbox Series / One / Elite 无线手柄与手柄耳机 |
| **Corsair 海盗船** | Void / Bragi HID 协议 | Virtuoso、Void、HS80、Dark Core、K65/K70 等 |
| **SteelSeries 赛睿** | Arctis / Nova / GameBuds / Aerox 协议 | Arctis 7/9/Pro、Arctis Nova、GameBuds、Aerox 鼠标 |
| **HyperX 极度未知** | Cloud / Alpha / Flight 协议 | Cloud II / III Wireless、Cloud Alpha Wireless、Cloud Flight |

### 2. 蓝牙真无线耳机多仓位（Winsock2 RFCOMM 直连）

除 Windows 原生蓝牙电量外，支持通过蓝牙 RFCOMM 读取 **左耳 / 右耳 / 充电仓（L / R / 仓）** 独立电量：

- **Nothing / CMF**：Nothing Ear / Ear (a) / Ear (2) / CMF Buds 系列
- **Sony 索尼**：WH-1000XM / WF-1000XM / LinkBuds 等（MDR v1 / v2 协议）
- **Samsung 三星**：Galaxy Buds / Live / Pro / FE 系列
- **Anker 声阔**：Soundcore Liberty / Space / Life 系列

### 3. ODM 公模与厂商家族协议（13 大家族）

兼容现有协议的新型号还可通过 [外设插件接入指南](docs/外设插件接入.md) 放置 `.wmon` 描述文件扩展，无需重新编译。

| 家族 / 驱动 | 协议特征 | 代表品牌与型号 |
|---|---|---|
| **达尔优 A950** | `0xFF02` Feature + `0xFF01` Input，命令 `0x04` | 达尔优 A950 / A950 Pro 等 |
| **Weisheng 键盘** | `0xFF1C:146` Output（report 4，命令 26） | VGN S99 等 |
| **GameSir 手柄** | `0xFFA0:1`（`0x07 → 0x06`） | 盖世小鸡超新星 / Cyclone 等 |
| **Compx 17 字节** | `0xFF02` Feature + `0xFF01` Input，`0x55` 校验 | Scyrox、VXE、Pulsar、黑爵 AJAZZ、红龙、达摩鲨等 |
| **Sinowealth 65 字节** | 65B Feature，签名 `02 00 83` | Glorious、WLmouse、G-Wolves、LAMZU、雷神 |
| **Nordic 64 字节** | 64B Output，`0xA1` 校验 | CHAOS、仁魔、达摩鲨、唯硕 |
| **ATK / Bitmouse / Holtek** | ATK / VXE 鼠标与键盘协议 | ATK F1/X1/Z1、VXE R1/Dragonfly、迈从 MCHOSE 等 |
| **NearLink 星闪 & Icarus** | 星闪 / Icarus 无线鼠标协议 | 雷柏 Rapoo VT、星闪鼠标系列 |
| **Blk / Airoha / Semico / Sonix / Raigor** | 音频与外设公模协议簇 | 多品牌无线耳麦、机械键盘、蓝牙/2.4G 鼠标 |
| **被动手柄与厂商扩展** | Flydigi / BEITONG / 8BitDo / Rapoo VT | 飞智、北通、八位堂、雷柏 VT 系列 |

完整验证清单与型号表见 [docs/已支持设备清单.md](docs/已支持设备清单.md)。

### 4. 通用兜底（零驱动配置）

| 通道 | 覆盖范围 | 说明 |
|---|---|---|
| **Windows 蓝牙设备属性** | BLE GATT Battery Service (`0x180F`) / 经典蓝牙 HFP | 覆盖绝大多数蓝牙耳机、真无线、BLE 键鼠 |
| **标准 HID Battery** | `0x06:0x20` / `0x85:0x65` / `0x85:0x66` | 按 `LogicalMin..Max` 自动归一化 |
| **未知设备自动识别（可选）** | 开启后自动试探兼容帧结构并缓存映射 | 默认关闭，可在「性能」页按需启用 |

---

## 安装与使用

- **安装包（推荐）**：前往 [Releases](https://github.com/lllll081926i/WirelessMonitor/releases) 下载 `WirelessMonitor-0.5.0-x64-Setup.exe`，按向导安装（默认按当前用户安装，无需管理员权限）。
- **绿色便携版**：下载 `WirelessMonitor-portable.zip`，将 `WirelessMonitor.exe` 与 `WirelessMonitorSettings.exe` 解压至同一目录，双击 `WirelessMonitor.exe` 即可运行。
- **操作方式**：
  - **左键**任务栏挂件：打开极简快捷菜单（打开设置中心 / 立即刷新 / 退出）。
  - **右键**任务栏挂件：直接打开原生 GPUI 设置中心。
  - **鼠标悬停**：查看每台设备的精确电量、充电状态、耳机多仓位（L/R/仓）与预计续航。
- **卸载**：安装包版可在 Windows「应用和功能」一键卸载；便携版退出程序后删除目录及配置文件即可。

---

## 轮询策略、休眠唤醒与通知

### 三档轮询调度

| 档位 | 活跃厂商设备 | 充电中 | 已知蓝牙设备 | 手柄接收器 |
|---|---:|---:|---:|---:|
| **极省电** | 900 秒 | 120 秒 | 30 秒 | 30 秒 |
| **智能平衡** | 60 秒 | 20 秒 | 10 秒 | 15 秒 |
| **实时电竞** | 15 秒 | 10 秒 | 5 秒 | 8 秒 |

支持 **离电自动省电**（笔记本拔掉电源自动切换省电节奏），并在接口路径未变时复用已缓存 HID 端点；支持「仅事件」模式关闭定期全量扫描。

### 智能休眠唤醒与蓝牙热插拔

- **按需 Raw Input 唤醒**：仅当接收器在线且设备进入休眠读不到电量时，临时订阅对应类别输入；移动鼠标或敲击键盘约 140 ms 后自动补读并立即解除订阅，在线设备零输入监听开销。
- **多路设备事件驱动**：同时监听 `GUID_DEVINTERFACE_HID`、`GUID_BTHPORT_DEVICE_INTERFACE`、`GUID_BLUETOOTHLE_DEVICE_INTERFACE` 与 `DBT_DEVNODES_CHANGED`，热插拔与蓝牙耳机连上即现。
- **分阶段低电与充满电提醒**：支持按设备自定义低电量阈值（带迟滞防抖）及 `≤10%`、`≤5%` 紧急低电提示；开启「充满电提醒」后设备充至 100% 弹出一次性气泡通知。

---

## 本地存储与隐私

完全离线运行，**无任何联网请求或遥测**：

- **配置文件**：优先保存在程序目录 `WirelessMonitor.cfg`（若目录只读则自动回退到 `%LOCALAPPDATA%\WirelessMonitor\WirelessMonitor.cfg`），纯文本可手工编辑。
- **电量历史**：开启后记录至 `%LOCALAPPDATA%\WirelessMonitor\battery_history.tsv`（自动节流、30 天滚动裁剪与 1.5 MB 上限，可在「关于」页一键清空）。
- **自动识别缓存**：`%LOCALAPPDATA%\WirelessMonitor\autodetect.tsv`（仅在手动开启「未知设备自动识别」时生成）。
- **唯一注册表项**：开启「开机自启」时写入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`。

---

## 命令行与诊断

在程序目录打开 PowerShell（图形子系统程序可通过管道或 `Start-Process -Wait` 等待输出）：

```powershell
.\WirelessMonitor.exe --list | Out-String          # 列出当前识别的设备与实时电量
.\WirelessMonitor.exe --dump [输出路径]             # 导出 HID 集合、蓝牙节点与报文诊断报告
.\WirelessMonitor.exe --plugins | Out-String       # 检查内置与外部 .wmon 插件注册表
.\WirelessMonitor.exe --quit                       # 优雅退出正在运行的后台守护进程
```

兼容内置协议的新设备可将描述文件放入程序旁的 `plugins/*.wmon`，详见 [外设插件接入指南](docs/外设插件接入.md)。

---

## 源码结构与构建

| 模块 | 职责 |
|---|---|
| `crates/wmon-core/src` | 设备模型、名称与形态推断、配置持久化、IPC 协议、本地电量历史与续航估算 |
| `crates/wmon-daemon/src/drivers` | 旗舰品牌直连驱动、蓝牙耳机 RFCOMM 多仓位驱动、ODM 家族与手柄驱动 |
| `crates/wmon-daemon/src/plugins` | 内置 VID/PID 注册表、外部 `.wmon` 描述文件解析与冲突校验 |
| `crates/wmon-daemon/src/render.rs` | 6 套风格 × 9 种设备形态 SDF 高精度任务栏光栅化渲染器 |
| `crates/wmon-daemon/src/widget.rs` | 主任务栏与多显示器副屏分层挂件定位、热区交互与托盘图标 |
| `crates/wmon-daemon/src/{hid,proto,discovery,poller}.rs` | HID 事务、协议编解码、通道合并与后台轮询调度 |
| `crates/wmon-settings/src` | 原生 GPUI 设置中心（5 页布局、矢量画廊、电量趋势图、浅/深主题与 IPC 客户端） |

安装 Rust MSVC 工具链与 Windows SDK 后即可构建：

```powershell
cargo build --workspace --release --locked
cargo test --workspace --release --locked
cargo clippy --workspace --release --locked --all-targets -- -D warnings
```

将构建产物中的 `WirelessMonitor.exe` 与 `WirelessMonitorSettings.exe` 放在同一目录运行即可。

---

## 逆向资料、致谢与许可

- 仓库 `ex/` 目录保留了达尔优 A950、VGN S99、GameSir 超新星等设备的协议分析文档与只读报文日志。
- 任务栏挂件定位思路参考了开源项目 [Wireless-Device-Battery-Monitor](https://github.com/hanzhi713/Wireless-Device-Battery-Monitor)；图标几何参考自 [Lucide](https://lucide.dev)（ISC 许可）。
- 本项目沿用 **GPL-3.0** 开源协议，详见 [LICENSE](LICENSE)。
