# Dareu A950 无线鼠标 —— 协议逆向与独立实现

官方驱动已拆解完毕，并在**真机**（2.4G 接收器）上完成只读验证：
电量读取与灯光读取都能正确工作。写 EEPROM 的能力保留，但默认关闭。

👉 **先看 [`INDEX.md`](INDEX.md)**（索引）或 [`docs/README.md`](docs/README.md)（速览+上手）。

## 结论

```
VID 0x260D

命令下行：usage_page 0xFF02, 17 字节 Feature Report, report id 0x08
应答上行：usage_page 0xFF01, 17 字节 Input   Report, report id 0x09
校验：chk = (0x55 - sum(frame[0..15])) & 0xFF   （两个方向同式）

电量：命令 0x04  →  应答 body[5] = 电量%   body[6] = 充电中
灯光：全部在 EEPROM，读用命令 0x08、写用命令 0x07
      0xA0  灯效主控块（线上模式/主色/辅色 + 块校验，7 字节）
      0x2C  8 分区色表（R,G,B,0x55-R-G-B，32 字节）
      0x04  亮度档  0x0A 速度档  0xA9 DPI 灯色  0xB1 DPI 指示灯  0xB3 LOGO
      （0x60 不是 16 分区色表，而是 12 条按键映射记录）
```

> **真机实测的重要修正**（原文档在这三处是错的）：
> 1. 应答不在同一个 feature report 里，而是**另一个 HID 集合**的 Input Report，
>    report id 是 `0x09`。原来用 `get_feature_report(0x08, 17)` 读到的永远是全零。
> 2. EEPROM 读的单包长度上限是 **10** 字节，不是 16。
> 3. EE `0x60` 不是 16 分区色表，是 `KM=12` 条按键映射记录；
>    往那里写 RGB 会破坏按键配置。

## 用法

```bash
# 依赖：pip install hidapi
# 本机 Python：D:\miniforge\envs\vgn\python.exe

python code/cli.py status          # 电量 + 充电 + 在线位（只读）
python code/cli.py light           # 灯光现状：模式/颜色/亮度/8 分区色表（只读）
python code/cli.py light --wait 60 # 鼠标休眠时，等它醒来再读
python code/cli.py probe           # 列出 HID 集合与命令/应答通道（只读）
python code/cli.py frames          # 不连设备，打印所有帧
```

写操作必须显式授权，且会改鼠标持久配置：

```bash
python code/cli.py dump --addr 0 --len 0x100 --out backup.bin   # 先备份
python code/cli.py led --mode 4 --bright 8 --speed 5 --rgb 255,0,255 --allow-write
python code/cli.py zones --color 255,0,0 --color 0,0,255 --allow-write
```

Python 里用：

```python
import dareu950 as d
with d.A950.open() as m:            # 只读会话
    print(m.transport, m.read_status())
    print(m.read_lighting().describe())

with d.A950.open(allow_write=True) as m:   # 写会话
    m.set_led(mode=4, brightness=8, speed=5, rgb=(255, 0, 255))
```

## 可信度

| 验证 | 结果 |
|---|---|
| 离线回归（帧 vs 记录字节） | `tests/test_frames.py` 全 PASS |
| **真机只读回归**（真机抓到的帧重放） | `tests/test_readonly_real.py` 13 项全 PASS |
| 真机只读实测（电量/灯光） | `tests/probe_readonly.py` → `evidence/readonly-probe.log` |
| 厂商 oracle（库帧喂回 OemDrv 打包函数） | `tests/test_oracle.py`（需 unicorn） |
| 可复现证据 | `python 3_emu/verify_all.py` → `evidence/verify.log` |

仍未确认的点（线上模式反向映射、DPI 表地址、0xAF 语义、蓝牙集合布局等）
都列在 [`docs/unknowns.md`](docs/unknowns.md)，不含糊其辞。

## 安全边界

* **默认只读**：`A950.open()` 不带 `allow_write=True` 时，所有写方法直接抛
  `PermissionError`；CLI 的写子命令必须加 `--allow-write`。
* `zones` 只接受 ≤8 个颜色 —— 9 个及以上会写到 EE 0x60 的按键映射区，已拒绝。
* `dpi` 必须显式给 `--addr` —— DPI 表地址尚未确认，EE 0x0C 已被真机 dump 否定。
* 读操作（电量、在线位、EEPROM 读）无风险；EEPROM 读的唯一前提是设备在线。

## 目录

```
INDEX.md      总索引
docs/         9 篇文档：协议、电量、灯光、DPI、传输、逆向笔记、未知项、交接
code/         dareu950.py（协议库）+ cli.py（命令行，默认只读）
tests/        离线回归 + 真机帧重放回归 + 真机只读探测
evidence/     帧证据、真机只读日志、EEPROM 快照、反编译产物
3_emu/        unicorn 模拟器与实验脚本
0_extract/    官方安装包解包产物（OemDrv.exe、Cfg.ini、皮肤）
1_recon/      字符串 / RTTI 提取
2_static/     全量反汇编（压缩）
OemDrv.exe    主程序副本（协议实体）
```

