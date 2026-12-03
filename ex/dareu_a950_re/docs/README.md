# 达尔优 A950 无线鼠标 · 协议逆向与独立实现

> 目标：不装官方驱动、不依赖 OemDrv.exe，直接通过 HID 拿电量、读/改灯光。
> 方法：官方安装包 `Dareu A950 Setup v1.0 20220318.exe` → 解包 → `OemDrv.exe` 静态逆向
> → unicorn 指令级模拟厂商自己的打包函数 → 写真机库 → **再到真机上只读验证 + 反推修正**。

## 结论速览

| 项目 | 值 | 依据 |
|---|---|---|
| USB VID | `0x260D`（达尔优） | 真机 |
| 实测 PID | `0x1074`（product_string = `2.4G Wireless Receiver`） | 真机 |
| 另一 PID | `0x1084`（`Cfg.ini` 的 `PID`，本机未枚举到） | Cfg.ini |
| 命令下行集合 | `usage_page 0xFF02`，17 字节 **Feature** Report，report id `0x08` | 真机 |
| 应答上行集合 | `usage_page 0xFF01`，17 字节 **Input** Report，report id `0x09` | 真机 |
| 校验 | `chk = (0x55 - sum(frame[0..15])) & 0xFF`（双向同式） | 真机 + 模拟 |
| 电量 | 命令 `0x04`，应答 `body[5]`=电量%，`body[6]`=充电中 | 真机 |
| 灯光 | 全部在 EEPROM：读 `0x08`、写 `0x07` | 真机 + 模拟 |
| EEPROM 单包上限 | **10 字节**（`len=11` 起应答 status=1） | 真机 |
| EEPROM 读前提 | 命令 `0x03` 的 `body[5] == 1`（设备在线） | 真机 |

> **三个在真机上被推翻的旧结论**（原文档都写错了）：
> 1. 应答**不是**回填到同一个 feature report —— 是另一个 HID 集合的 Input Report。
> 2. EEPROM 单包读上限是 **10**，不是 16。
> 3. EE `0x60` **不是** 16 分区色表 —— 是 12 条按键映射记录（与 `Cfg.ini` 的 `KM=12` 吻合）。

## 目录

```
dareu_a950_re/
├─ docs/
│  ├─ README.md            本文件：速览 + 上手
│  ├─ protocol.md          完整协议：双通道、帧格式、命令表、休眠语义
│  ├─ battery.md           电量/充电读取链路（含真机应答逐字节解析）
│  ├─ lighting.md          灯光：主控块、8 分区色表、亮度/速度、EE 0x60 修正
│  ├─ dpi.md               DPI 表编码（地址仍未定，0x0C 已被否定）
│  ├─ transports.md        HID 集合布局、2.4G / 蓝牙差异、其它平台坑
│  ├─ reverse-notes.md     逆向过程、关键地址、踩过的坑
│  ├─ unknowns.md          还没确定的部分（诚实清单）
│  └─ HANDOFF.md           交接
├─ code/
│  ├─ dareu950.py          协议库（默认只读，写操作需显式授权）
│  └─ cli.py               命令行工具（默认只读）
├─ tests/
│  ├─ test_frames.py       帧编码回归（对拍已抓证据）
│  ├─ test_readonly_real.py 真机帧重放回归（13 项）
│  ├─ test_oracle.py       与厂商函数 oracle 对拍（需 unicorn）
│  └─ probe_readonly.py    真机只读探测，生成 evidence/readonly-probe.log
├─ evidence/
│  ├─ frames.md            逐帧证据（模拟器）
│  ├─ readonly-probe.log   真机只读实测日志（电量/灯光/EEPROM 快照）
│  ├─ eeprom_readonly.bin  真机 EEPROM 0x0000..0x00FF 只读快照
│  ├─ verify.log           模拟器一键复现的完整输出
│  └─ disasm/              关键函数反编译产物
└─ 3_emu/                  unicorn 模拟器与实验脚本（可复现）
```

## 30 秒上手

本机 Python 环境：`D:\miniforge\envs\vgn\python.exe`（已装 hidapi）。

```bash
# 只读（无风险）
python code/cli.py status            # 电量 + 充电 + 在线位
python code/cli.py light             # 灯光现状：模式/颜色/亮度/8 分区色表
python code/cli.py light --wait 60   # 鼠标休眠时，等它醒来再读
python code/cli.py probe             # 列 HID 集合，看命令/应答通道
python code/cli.py frames            # 不连设备，打印所有帧

# 写入（会改鼠标持久配置，必须先备份）
python code/cli.py dump --addr 0 --len 0x100 --out backup.bin
python code/cli.py led --mode 4 --bright 8 --speed 5 --rgb 255,0,255 --allow-write
python code/cli.py zones --color 255,0,0 --color 0,0,255 --allow-write
```

Python 里用：

```python
import dareu950 as d

with d.A950.open() as m:                       # 只读会话
    print(m.transport, m.read_status())        # 电量 100%  (电池供电)
    print(m.read_lighting().describe())        # 模式/主色/亮度/分区色表

with d.A950.open(allow_write=True) as m:       # 写会话
    m.set_led(mode=4, brightness=8, speed=5, rgb=(255, 0, 255))
```

## 为什么可信

1. **不是猜的**：所有下行帧都用 unicorn 跑厂商自己的函数
   （`0x449630` 打包、`0x448A50` 写 EEPROM、`0x449520` 读电量、`0x448F20` 写灯表），
   拿到的是它真正塞进 `HidD_SetFeature` 的字节。
2. **双向校验**：`tests/test_oracle.py` 把库生成的每一帧再喂回厂商打包函数，
   字节必须完全一致。
3. **真机复核**：真机上只读抓到的帧与解码结果全部留档
   （`evidence/readonly-probe.log`），并由 `tests/test_readonly_real.py` 离线重放。
4. **两份独立证据互证**：`Cfg.ini` 的 `DC=` 五个颜色与真机 EE `0x2C` 前 5 组逐字节相同；
   `LedOpt2=6,6,…` 与真机 EE `0xA0` 的两个辅色 150 对得上（`PAL_MAIN[6]=150`）。

## 安全边界

* **默认只读**：`A950.open()` 不带 `allow_write=True` 时，所有写方法抛
  `PermissionError`；CLI 写子命令必须加 `--allow-write`。
* `zones` 只接受 ≤8 个颜色 —— 更多会落到 EE 0x60 的按键映射区，已显式拒绝。
* `dpi` 必须显式 `--addr` —— DPI 表地址未确认，EE `0x0C` 已被真机 dump 否定。
* 读操作（电量、在线位、EEPROM 读）无风险；EEPROM 读的唯一前提是设备在线。
* 休眠时 `0x04` 返回的是接收器缓存值，`Status.online=False` 会明确标出。

