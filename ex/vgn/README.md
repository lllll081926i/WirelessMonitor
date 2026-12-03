# VGN HUB 逆向资料库

> 对象：`VGN_VHUB_installer.exe`（VGN VHUB 4.0.11）+ 网页客户端 `https://drive.vgnlab.com.cn/`
> 目标：搞清楚**电量读取**与**灯光控制**的完整 HID 协议，2.4G / 有线全支持，供第三方程序直接复用。

---

## 先读这一页

完整文档目录见 **[docs/00_索引.md](docs/00_索引.md)**。

| 你想做的事 | 看这个 |
|---|---|
| 快速了解整体架构、谁在跟设备说话 | [docs/01_概览与架构.md](docs/01_概览与架构.md) |
| 我的设备是哪个协议家族、reportId 多少 | [docs/02_设备VID_PID对照表.md](docs/02_设备VID_PID对照表.md) → [02a 鼠标](docs/02a_设备表_鼠标.md) / [02b 键盘](docs/02b_设备表_键盘.md) |
| **怎么读电量** | [docs/04_电量读取.md](docs/04_电量读取.md) |
| **怎么调灯** | [docs/05_灯光控制.md](docs/05_灯光控制.md) |
| 鼠标 Flash 每个字节是什么 | [docs/06_鼠标Flash映射.md](docs/06_鼠标Flash映射.md) |
| 键盘逐键 RGB 怎么发 | [docs/07_键盘灯效与逐键自定义.md](docs/07_键盘灯效与逐键自定义.md) |
| 2.4G 有什么坑 / 蓝牙到底能不能用 | [docs/08_2.4G与蓝牙.md](docs/08_2.4G与蓝牙.md) |
| 直接抄帧格式 | [docs/09_帧格式速查.md](docs/09_帧格式速查.md) |
| 全部枚举值（命令码/模式号） | [docs/12_协议枚举全集.md](docs/12_协议枚举全集.md) |
| 产品型号 ↔ CID/MID | [docs/11_产品识别表.md](docs/11_产品识别表.md) |
| 我是怎么逆向的 | [docs/10_反编译过程记录.md](docs/10_反编译过程记录.md) |
| 用 C# / Rust / Node / Android 写自己的驱动 | [docs/13_第三方集成指南.md](docs/13_第三方集成指南.md) |
| 按键/宏的键码 | [docs/14_按键编码表.md](docs/14_按键编码表.md) |
| **代码跑不通 / 设备被写坏 / 怀疑文档写错** | [docs/15_实测复盘_weisheng_踩坑与勘误.md](docs/15_实测复盘_weisheng_踩坑与勘误.md) |

---

## 三句话结论

1. **全部通信走 HID**，没有内核驱动（安装包里没有 `.sys`/`.inf`）。WebHID ↔ hidapi 语义一致，任何语言都能复刻。
2. **电量没有统一命令**：每个家族用自己的"状态/配置/功能块"承载，按 `customDeviceType` 查表（`data/battery_matrix.json`）。
3. **灯光分三层**：接收器指示灯 / 设备整体灯效 / 逐键 RGB 矩阵；键盘几乎都是"读整块配置→改字节→整块写回"。

**蓝牙**：官方明确不支持（客户端原话"驱动无法识别蓝牙模式连接，请使用2.4G接收器或连接线"），全仓库无 Web Bluetooth / GATT 代码。可行路径见 `docs/08`。

> ⚠️ **动手前先读 [docs/15 实测复盘](docs/15_实测复盘_weisheng_踩坑与勘误.md)**。
> 仓库的帧构造是对的，但传输层与若干字段偏移存在已知问题（24 条清单 + 逐条勘误），
> 直接照抄旧文档写代码会读不到电量、读不出灯效，甚至把设备配置写坏（有具体救回流程）。

---

## 目录

```
vgn_hub_re/
├── README.md                       ← 本文件
├── docs/                           逆向文档（18 篇，见下表）
├── data/                           机器可读数据（说明见 data/README.md）
│   ├── device_table.json           161 条 VID/PID/usagePage/reportId
│   ├── product_table.json          CID/MID → 产品名（8 组 153 条）
│   ├── battery_matrix.json         14 个家族的电量读取方法
│   ├── protocol_spec.json          17 个家族的协议元数据（通道/长度/CRC/字段）
│   ├── enums.json                  26 组协议枚举
│   ├── light_modes_all.json        每个家族的灯效模式编号 + 中文名
│   ├── cidmid_series.json          MID → 系列归属
│   ├── frames_web.tsv              169 条原始帧构造（含所属方法）
│   ├── frames_app.tsv              17 条（Electron 版）
│   └── jsc_strings.txt             主进程字节码里的符号（未反编译，仅参考）
├── tools/                          （说明见 tools/README.md）
│   ├── vgnhid/                     ★ 协议库（Python，可直接 import）
│   ├── vgn_battery.py              CLI：读电量
│   ├── vgn_light.py                CLI：调灯（写入前自动备份、写入后回读校验）
│   ├── vgn_repair_ws.py            ★ CLI：weisheng 键盘（S99 等）功能块诊断与修复
│   ├── vgn_probe_ws.py             ★ CLI：weisheng 键盘全量只读体检（结构上不可能写入）
│   ├── vgn_dump_flash.py           CLI：导出鼠标 Flash 并解析
│   ├── vgn_sniff.py                CLI：抓/重放报文
│   ├── gen_device_doc.py           生成 02a/02b
│   ├── gen_enum_doc.py             生成 12
│   ├── extract_*.py / build_enums.py / dump_frames.py   逆向辅助脚本（路径待修，见 docs/15）
│   └── repro_all.sh                一键从安装包复现全部产物
├── raw/                            反编译中间产物
│   ├── pretty/                     美化后的 JS（当前仅存一个 0 字节占位文件，见 docs/15 §9.8）
│   └── classes/{web,app}/          按类切分的单文件（web 25 / app 43）
└── INSTALL_NOTES.txt               安装包与解包目录说明（01_installer/ 等目录已删除）
```

> 注意：`00_web/`、`01_installer/`、`02_extract/`、`03_app/` 已不在仓库内；
> `raw/pretty/` 下的美化 JS 也已缺失，因此 `data/*.json` 无法靠现有脚本重新生成（见 docs/15 §9.8）。

---

## 5 分钟上手

```bash
# 1) 退出 VGN VHUB（HID 设备独占）
# 2) 装依赖
pip install hidapi

# 3) 看有哪些 VGN 设备（Windows 上把 python3 换成 python）
cd tools && python vgn_battery.py --list

# 4) 读电量
python vgn_battery.py

# 5) 调灯（鼠标：静态红色，亮度 3，速度 2；键盘模式号见表 docs/05）
python vgn_light.py --mode 2 --color ff0000 --brightness 3 --speed 2

# 6) 读回当前灯效
python vgn_light.py --info

# 7) 鼠标：导出完整 Flash 镜像（看所有设置）
python vgn_dump_flash.py -o flash.bin

# 8) 键盘（weisheng 系）：先只读体检，确认无误再动写入
python vgn_probe_ws.py
```

在自己代码里用：

```python
import sys; sys.path.insert(0, 'tools')
from vgnhid import transport, devices, proto_ea

rec = next(r for r in transport.list_devices() if r['vgn']['type'] == 'vgn-y2')
rid = rec['vgn']['report_id']
ch = transport.HidChannel(rec['path'], rid)

ch.send_report(proto_ea.cmd_online(rid), rid)     # 先问在线
ch.send_report(proto_ea.cmd_battery(rid), rid)    # 再问电量
print(proto_ea.parse_input(ch.read(16, 300), rid))
# {'cmd': 4, 'level': 87, 'charging': False, 'voltage': 3980, ...}

ch.send_report(proto_ea.cmd_set_light(2, 255, 0, 0, 2, 3, rid), rid)   # 鼠标静态红（mode 2）
ch.close()
```

---

## 设备支持矩阵

| 系列 | 家族 | 电量 | 灯效 | 逐键 | 状态 |
|---|---|---|---|---|---|
| 飞龙 Y2 / F2 / F1 SE / F1 MOBA | `vgn-y2` `vgn-f1-pm` | ✅ | ✅ Flash 160 | ✅（自定义模式） | 完整 |
| Dragonfly King | `vgn-king` | ✅ | 仅接收器 | — | 完整（灯效固件内置） |
| 飞龙 3 Turbo / F1 V5 / MINI Turbo | `vgn-kc2` | ✅ | 仅接收器 | — | 完整（灯效固件内置） |
| Falcon3 / F1 V2 Extreme | `vgn-ldMs` | ✅ | 仅接收器 | — | 完整 |
| 飞龙 3 Ultra / F2 V2 Ultra | `vgn-ry-mouse` | ✅ | 部分 | — | 电量完整 |
| F1 V2 SE+/Pro+ / M3 SE+ | `vgn-byMs` | ✅ | SDK | SDK | 电量完整，灯效走 SDK |
| 飞龙 3 SE/Pro / F1 V2 Pro/SE | `yongjiaxin` | ✅ | ✅ | ✅ | 完整 |
| Neon75 / Air / He / Turbo | `rongyuan` | ✅ | ✅ | ✅ | 完整 |
| V98Pro / V2 / S99 / S87 / VXE75 / N75 Pro | `weisheng` | ✅ | ✅ | ✅ | 完整 |
| V98Pro V3/V4 / N87 / N75 V2 / V87 V2 / V108 | `beiying` | ✅ | ✅ | ✅ | 完整 |
| FLASH68 / FLASH68+ | `arbit` | ✅ | ✅ | ✅ | 完整 |
| N87（yjx） | `yjxkeyboard` | ✅ | ✅ | — | 完整 |
| Flash75 / Neon75 Extreme | `flash75` / `flashextreme` | SDK | SDK | SDK | 帧格式与命令号已提取（`docs/05` 第 4 节），灯效枚举在 bytech/sparklink SDK 内部 |
| V98Pro V4 / V87Pro V2 | `bykeyboard` | SDK | SDK | SDK | 同上；电量可用 `getDeviceStatus()`（cmd 130）直接读 |

---

## 免责与使用边界

这些资料来自对**自己拥有的安装包**的静态分析，用于：
- 给自己写第三方驱动/脚本（Linux/ARM 板、自研上位机、HomeAssistant 集成等）
- 修复官方驱动不支持的功能
- 研究与学习

设备固件的 Flash 写入是不可逆的，`WriteFlashData` 打到保留区可能导致设备变砖。改之前先 `vgn_dump_flash.py` 备份。
