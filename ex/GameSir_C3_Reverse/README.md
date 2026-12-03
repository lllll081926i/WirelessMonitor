# GameSir 私有 HID 协议逆向结果（C3/N3S 族 + 超新星专题）

**逆向对象**：`GameSir Connect Setup 1.17.5.exe`（NSIS → `app-32.7z` → Electron `app.asar`）
**结论用途**：让第三方软件能直接读写手柄的 HID 报文 —— 重点是**读电量**，其次是**灯效内容**。
**本文档集状态**：C3/N3S 族（`0xFF7A`）协议已还原；超新星（`0xFFA0`）**已真机读出电量**。

---

## ⚠️ 先确认你手上是哪一族（两族协议完全不同）

GameSir 手柄分两套互不兼容的私有协议，**按接口 `usagePage` 区分，不要按 PID**：

| | `0xFFA0`（65440） | `0xFF7A`（65402） |
|---|---|---|
| 机型 | **超新星 / Super Nova / T4NPro / T3Pro** | C3 / N3S / T4N2 |
| 输出 report id | `0x07` | `0x00` |
| 帧头 | `[len][cmd][sub]` | `[cmd][action][len]` |
| 校验和 | **无** | 累加和 |
| 读电量请求 | `07 03 0A 01` + 28×`00`（32 字节） | `00 20 00 04 24` + 60×`00`（65 字节） |
| 电量位置 | 应答 `[13]` | 应答 `[21]` |
| 文档 | **[supernova/](supernova/README.md)** | 本目录其余文档 |

> **真机实测**：`VID_3537&PID_103E`（`GameSir-Dongle`）= 超新星 / T4NPro 无线，接口是 **`0xFFA0`**（in=64, out=32）。
> 用本文后面那套 `00 20 00 04 24` 对它**无效**，`WriteFile` 直接返回 `err=87`。
> 超新星请直接看 **[supernova/README.md](supernova/README.md)**。

---

## 一、最快用法（C3 / N3S 族读电量）

```bash
cd python
pip install hid            # 唯一依赖
python3 scripts/discover.py        # 看一眼接口在不在
python3 scripts/read_battery.py    # 读电量
python3 scripts/read_battery.py --field battery   # 只要一个数字
python3 scripts/read_battery.py --json            # 给别的程序用
```

**不想装 Python？** Windows 上直接：

```powershell
powershell -ExecutionPolicy Bypass -File windows\Read-Battery.ps1
powershell -ExecutionPolicy Bypass -File windows\Read-Battery.ps1 -Field battery
```

或用 `windows\BatteryReader.cs`（C#，无第三方依赖）集成进自己的程序。

不装任何东西也行 —— 只要你能往 HID 写 65 字节，报文就是这 5 个字节：

```
写: 00 20 00 04 24      report id 0x00 + 64 字节帧，尾部补 0 到 65 字节
收: 20 00 23 + 31 字节载荷 + 校验
    载荷[18] = 电量 0..100      载荷[19] = USB/充电在位
    等价于整帧[21] / 整帧[22]
```

详见 [docs/02_battery.md](docs/02_battery.md)。

---

## 二、目录结构

```
GameSir_C3_Reverse/
├── README.md                       ← 本文件，总索引
├── protocol_spec.json              机器可读协议描述（给程序解析用）
├── supernova/                      ★ 超新星 / T4NPro（0xFFA0 协议）专题，已真机验证
│   ├── README.md                   三个坑 + 最快用法
│   ├── docs/                       帧格式 / 错误码 / 身份确认
│   ├── evidence/17_verified_traffic.md   真机实测报文（最终依据）
│   └── tools/                      Python + PowerShell 读电量脚本
├── 00_installer/
│   └── GameSirConnect_1.17.5.exe   原始安装包（SHA-256 见 docs/09_reverse_notes.md）
├── docs/
│   ├── 00_cheatsheet.md            ★ 速查卡（一页看完，可打印）
│   ├── 01_protocol_overview.md     帧格式、校验、传输层、时序
│   ├── 02_battery.md               ★ 电量读取（含第三方软件接入）
│   ├── 03_connection_modes.md      ★ USB 有线 / 2.4G / 蓝牙 三种连接
│   ├── 04_lighting.md              ★ 灯光报文（模式/HSV/亮度/速度/回读）
│   ├── 05_device_table.md          VID/PID/usagePage 设备表
│   ├── 06_command_reference.md     全部指令号与载荷布局
│   ├── 07_input_reports.md         0xF4 实时输入 / 0xF5 映射 / 0xF6 灯珠
│   ├── 08_integration_guide.md     第三方软件接入示例（C# / Node / C / Python）
│   └── 09_reverse_notes.md         逆向过程、证据链、复现步骤
├── python/
│   ├── README.md                   每个脚本的说明与用法
│   ├── gamesir/
│   │   ├── c3_protocol.py          纯编解码（零依赖，可直接抄进别的项目）
│   │   ├── c3_hid.py               hidapi 传输层（枚举/请求队列/心跳）
│   │   └── __init__.py
│   ├── scripts/
│   │   ├── discover.py             枚举接口，标出 C3 配置接口
│   │   ├── read_battery.py         ★ 读电量（--watch / --json / --field / --all）
│   │   ├── battery_minimal.py      ★ 单文件版读电量，复制走就能跑
│   │   ├── light.py                ★ 读写灯光 + 抓灯珠上报
│   │   ├── hidmon.py               原始报文收发 / 监听 / dry-run
│   │   └── bt_gatt_battery.py      蓝牙模式：BLE GATT 0x2A19 读电量
│   └── tests/
│       ├── test_protocol.py        25 项编解码单测（不需要真机）
│       ├── test_channel_mock.py    11 项传输层单测（MockHid 假设备）
│       └── test_spec_consistency.py 11 项「文档↔代码」一致性校验
├── windows/                        Windows 原生实现（不装 Python 也能读）
│   ├── Read-Battery.ps1            PowerShell 脚本（注册表枚举 + P/Invoke）
│   ├── BatteryReader.cs            C# 类（可直接编译集成）
│   └── README.md                   两者用法与编译说明
├── evidence/                       逆向证据（官方原文片段 + 黄金向量）
│   ├── 00_README.md                证据清单与说明
│   ├── 01_c3_enums.js              指令号/动作号/灯效模式枚举
│   ├── 02_c3_codec.js              帧编解码 + 全部载荷编解码
│   ├── 03_c3_protocol_class.js     C3Protocol 类（谁在调哪个指令）
│   ├── 04_hid_channel.js           HID 写 65 字节、请求/响应匹配、超时
│   ├── 05_lighting_feature.js      灯光 UI↔协议 映射
│   ├── 06_c3_device_config.js      C3/N3S 设备描述（pid/usagePage）
│   ├── 07_c3_dll_macro.js          C3 宏录制走 DLL 的桥接
│   ├── 08_gs_pc3_firmware_protocol.h  厂商固件头文件（另一套 SAPJoy 指令集）
│   ├── 09_c3_proxy_battery_poll.js 电量轮询实现（60s 间隔）
│   ├── 10_reference_frames.txt     JS 官方编码器跑出的标准报文（黄金向量）
│   ├── beautified/
│   │   └── main.beauty.js.xz       完整 5.2 万行主进程源码（可 grep 复核任何结论）
│   └── leaked_sources/             安装包里误打包的 TS/JS 源码（含固件包格式线索）
└── tools/
    ├── asar_extract.py             app.asar 解包脚本（纯 Python，可复现）
    └── refvec.js                   黄金向量生成器（Node，把官方编码逻辑跑一遍）
```

---

## 三、核心结论速查

| 项目 | 值 |
|---|---|
| 厂商 VID | `0x3537` (13623, GameSir) |
| C3 有线 PID | `0x10ED` (4333) |
| C3 2.4G 接收器 PID | `0x10EF` (4335) |
| 配置接口判据 | `usagePage=0xFF7A` + `usage=0x0001` |
| 帧长 | 定长 64 字节，写入时前置 1 字节 `0x00` report id → 共 65 字节 |
| 帧头 | `[0]=cmd  [1]=action  [2]=length(=载荷+4)` |
| 校验 | `checksum = sum(frame[0:length-1]) & 0xFF`，放在 `frame[length-1]` |
| 电量指令 | `cmd=0x20 BaseInfo, action=0x00 Query` |
| 电量位置 | 响应载荷 **offset 18**（0..100）；offset 19 = USB/充电在位 |
| 灯光指令 | `cmd=0x27 Light`，`action=0 读 / 1 写 / 2 复位`，载荷 9 字节 |
| 心跳 | `21 00 04 25`，官方每 1000 ms 一次 |
| 电量轮询 | 官方每 60 s 一次（可自行加快，见 02） |
| 请求超时 | 官方 1800 ms |

---

## 四、连接方式支持情况（重要）

### C3 / N3S 族（`0xFF7A`）

| 连接 | PC 端能否读电量 | 走什么协议 | 文档 |
|---|---|---|---|
| USB 有线 `0x10ED` | ✅ 可以 | 本协议 `0x20` 帧 | [03](docs/03_connection_modes.md) |
| 2.4G 接收器 `0x10EF` | ✅ 可以 | **同一套** `0x20` 帧（接收器透传） | [03](docs/03_connection_modes.md) |
| 蓝牙 (HOGP) | ⚠️ 取决于固件是否暴露 `0xFF7A` 集合 | 优先尝试本协议；否则读标准 BLE 电量服务 `0x180F/0x2A19` | [03](docs/03_connection_modes.md) |

### 超新星 / T4NPro（`0xFFA0`）

| 连接 | PC 端能否读电量 | 走什么协议 | 文档 |
|---|---|---|---|
| 2.4G 接收器 `0x103E` | ✅ **已真机验证** | `07 03 0A 01`，应答 `[13]` | [supernova/](supernova/README.md) |
| USB 有线 `0x100E` | ✅ 推测可行（同一接口族） | 同上 | [supernova/](supernova/README.md) |
| 蓝牙 / DS4 / Switch 模式 | ❌ 无厂商通道，枚举不到 `0xFFA0` | — | — |

官方 PC 端（1.17.5）**只有 USB 与 2.4G 两条配置通道**：整个 `main.js` 里没有任何 BLE/GATT 代码（无 `noble`、无 `0x180F`/`0x2A19` 字面量），设备表也只列了 `0x10ED` / `0x10EF`。
所以蓝牙模式在 PC 上要分两条路走，脚本两条都给了：`read_battery.py`（HID 路线）与 `bt_gatt_battery.py`（BLE GATT 路线）。

---

## 五、怎么验证自己对不对

1. `python3 -m unittest discover -s tests` —— 47 项离线单测，验证帧格式/校验/偏移与官方实现一致。
2. `python3 scripts/hidmon.py --dry-run` —— 打印标准报文，和 `evidence/10_reference_frames.txt` 逐字节对。
3. 真机：`python3 scripts/read_battery.py`，再和 GameSir Connect 界面显示的电量对比（应完全一致）。
4. 灯效：`python3 scripts/light.py --mode 2 --rgb 255 0 0`，再用 `--dump` 抓 `0xF6` 灯珠上报，`r/g/b` 应接近 `(255,0,0)`。

---

## 六、已知限制 / 注意事项

- **独占**：同一时刻只能有一个进程打开该 HID 接口。跑脚本前先退出 GameSir Connect。
- **Windows 权限**：普通用户可读写 HID，无需管理员；若被安全软件拦截属正常现象。
- **蓝牙电量**：BLE 下 Windows 的 `hid` 库看不到 GATT 服务，需要 `bleak`；且 BLE 设备被系统 HID 栈占用时可能无法再连 GATT，必要时先在系统里"移除设备"再用脚本连。
- **不要乱发写指令**：`0x22 EnterUpgrade`、`0x2A FineCalibration`、`0x25 Calibration` 会改变设备状态；调灯、读电量安全。
- **帧长不要改**：必须 64 字节 + 前置 report id；某些平台（Windows）写短包会被 hidapi 截断导致无响应。

---

## 七、本次交付的自检结果

```
$ cd python && python3 -m unittest discover -s tests -v
Ran 47 tests in 0.334s
OK
```

| 测试文件 | 项数 | 覆盖 |
|---|---|---|
| `test_protocol.py` | 25 | 帧长/校验/report id 剥离/电量偏移/BCD 固件版本/灯光字段/0xF4/0xF5/0xF6/配置名 |
| `test_channel_mock.py` | 11 | 请求-响应匹配、跳噪声帧、超时、心跳、65 字节写、错 1 字节就失败 |
| `test_spec_consistency.py` | 11 | `protocol_spec.json` ↔ 代码双向一致（指令号/偏移/映射/已知报文） |

另外交叉验证：`tools/refvec.js`（Node，官方编码逻辑移植）与 `c3_protocol.py`（Python）
对 12 条标准报文逐字节比对，**全部一致**（见 `evidence/10_reference_frames.txt`）。

---

## 八、证据强度说明

- 帧格式、校验、指令号、电量偏移、灯光字段、UI↔协议映射：**来自官方 JS 实现的直接代码**（`evidence/` 内为原始片段），并用官方编码器跑出的字节流做了对照，属**确定**。
- 设备匹配（VID/PID/usagePage）：来自 `main.js` 设备表 + `sapjoyuniapis.dll` 内 `push pid / push 0x3537 / push 0xFF7A` 三元组反汇编，两处互相印证，属**高置信**。
- 蓝牙下的接口形态与 GATT 电量：**未在真机验证**（本环境无手柄），脚本已做成"自动探测 + 两条路线"，属**待实测**。
- 2.4G 透传行为：来自 `C3_Dongle` 与 `C3` 共用同一 `createC3DeviceConfig`（协议同构）的代码事实，**接线行为**属高置信但未实测。
