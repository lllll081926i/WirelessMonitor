# python/ —— 参考实现与脚本

```
gamesir/                库（可 import）
  c3_protocol.py        纯编解码，零依赖，可以直接抄走/翻译成别的语言
  c3_hid.py             hidapi 传输层：枚举、请求队列、心跳、超时
scripts/                命令行工具（能直接跑）
  discover.py           枚举 HID 接口，标出哪个是 C3 配置接口
  read_battery.py       读电量（主力脚本）
  battery_minimal.py    单文件版读电量，复制走就能跑，不依赖本项目
  light.py              读写灯光 + 抓灯珠回读
  hidmon.py             原始报文收发/监听/dry-run（调试与对照用）
  bt_gatt_battery.py    蓝牙下走 BLE GATT 0x2A19 读电量
tests/                  离线单测（不需要真机）
  test_protocol.py      帧/校验/偏移/灯光/上报 共 25 项
  test_channel_mock.py  传输层 11 项（MockHid 模拟设备）
  test_spec_consistency.py  文档↔代码一致性 11 项
```

## 依赖

```bash
pip install hid            # 必需（hidapi）
pip install bleak          # 可选，仅蓝牙 GATT 路线需要
```

## 快速开始

```bash
cd python

# 1. 看接口在不在
python3 scripts/discover.py

# 2. 读电量
python3 scripts/read_battery.py
python3 scripts/read_battery.py --field battery
python3 scripts/read_battery.py --json
python3 scripts/read_battery.py --watch 10

# 3. 不依赖本项目的单文件版
python3 scripts/battery_minimal.py

# 4. 灯光
python3 scripts/light.py --get
python3 scripts/light.py --mode 2 --rgb 255 0 0
python3 scripts/light.py --dump

# 5. 原始报文调试
python3 scripts/hidmon.py --dry-run
python3 scripts/hidmon.py --send "20000424"
python3 scripts/hidmon.py --listen 5

# 6. 蓝牙
python3 scripts/bt_gatt_battery.py --scan

# 7. 自测（无需设备）
python3 -m unittest discover -s tests -v
```

## 各脚本要点

### discover.py

按 `usagePage == 0xFF7A` 找接口，不管 pid。输出里 `★` 那行就是能发 0x20 帧的接口。

### read_battery.py

- 自动找接口（也可 `--path` 指定）
- 输出电量、充电状态、MAC、固件版本、构建日期、接收器版本
- `--field battery` 只输出数字，方便 shell/其他程序取值
- `--watch N` 常驻轮询
- `--all` 多设备
- 退出码：0 成功 / 1 无设备 / 2 通信失败

### battery_minimal.py

一个文件搞定，不 import 本项目任何模块。适合：把它复制到别的项目里直接用，
或作为"协议到底多简单"的证明（不到 120 行）。

### light.py

- `--get` 读当前灯效
- `--mode 0..4` + `--hue/--rgb/--sat/--val/--bright/--speed` 写灯效
- `--index 0/1/255` 左右灯独立控制
- `--dump` 开 RawReport 抓 `0xF6` 灯珠上报，验证实际颜色
- 写之前会先读一次，未指定的字段沿用设备当前值

### hidmon.py

调试利器：

- `--dry-run` 打印全部标准报文（对照 `evidence/10_reference_frames.txt`）
- `--send HEX` 直接发任意帧（不带 report id，自动补 0x00 和 0 填充）
- `--cmd BaseInfo --action Query` 按名字发
- `--listen N` 只听 N 秒，打印所有上报帧

### bt_gatt_battery.py

蓝牙模式专用：扫描 → 连接 → 读 `0x180F/0x2A19` → 可选订阅通知。
如果设备没有标准 Battery Service，会打印它实际有哪些 service，便于判断该走哪条路。

## 库用法

```python
import sys; sys.path.insert(0, "python")
from gamesir import c3_hid, c3_protocol as p

# 高层
with c3_hid.C3Channel(c3_hid.find_c3_paths()[0]) as ch:
    info = ch.get_base_info()
    print(info.battery, info.charging, info.mac_str, info.firmware_str)

    ch.set_light(p.light_from_ui(mode_ui=2, hue=240, brightness_percent=75))

# 低层（只要字节）
p.build_baseinfo_query()[:5].hex()      # '0020000424'
p.decode_baseinfo(payload).battery
```

## 自定义 transport

`C3Channel` 支持传入 `hid_factory`，方便：

- 单元测试（见 `tests/test_channel_mock.py` 的 `MockHid`）
- 走非 hidapi 的通道（例如你已有的 DLL 封装、或者把报文转发给另一台机器）

```python
ch = c3_hid.C3Channel(b"fake", hid_factory=lambda _p: MyTransport())
```
