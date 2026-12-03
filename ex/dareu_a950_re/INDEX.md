# 索引

| 想看什么 | 打开 |
|---|---|
| 30 秒上手 + 结论速览 | [`docs/README.md`](docs/README.md) |
| 完整帧格式、命令表、EEPROM 地图 | [`docs/protocol.md`](docs/protocol.md) |
| 电量怎么读（含真机应答布局） | [`docs/battery.md`](docs/battery.md) |
| 灯光怎么读/改（模式/分区/亮度/调色板） | [`docs/lighting.md`](docs/lighting.md) |
| DPI 表怎么编码（地址仍未定） | [`docs/dpi.md`](docs/dpi.md) |
| 2.4G 与蓝牙的 HID 集合布局 | [`docs/transports.md`](docs/transports.md) |
| 逆向过程、关键地址、踩过的坑 | [`docs/reverse-notes.md`](docs/reverse-notes.md) |
| **还没确认的部分** | [`docs/unknowns.md`](docs/unknowns.md) |
| 交接给下一步 | [`docs/HANDOFF.md`](docs/HANDOFF.md) |
| 逐条帧证据 | [`evidence/frames.md`](evidence/frames.md) |
| **真机只读实测日志 + EEPROM 快照** | [`evidence/readonly-probe.log`](evidence/readonly-probe.log)、[`evidence/eeprom_readonly.bin`](evidence/eeprom_readonly.bin) |
| 一键复现的输出 | [`evidence/verify.log`](evidence/verify.log)、[`evidence/oracle.log`](evidence/oracle.log) |
| 直接能跑的库 | [`code/dareu950.py`](code/dareu950.py) |
| 命令行 | [`code/cli.py`](code/cli.py) |
| 测试 | [`tests/test_frames.py`](tests/test_frames.py)、[`tests/test_readonly_real.py`](tests/test_readonly_real.py)、[`tests/test_oracle.py`](tests/test_oracle.py) |
| 真机只读探测脚本 | [`tests/probe_readonly.py`](tests/probe_readonly.py) |
| 模拟器（复现一切） | [`3_emu/README.md`](3_emu/README.md)、[`3_emu/harness.py`](3_emu/harness.py)、[`3_emu/verify_all.py`](3_emu/verify_all.py) |

## 一句话

A950 用两个 HID 集合通信：命令走 `usage_page 0xFF02` 的 17 字节 Feature Report
（report id `0x08`），应答走 `usage_page 0xFF01` 的 17 字节 Input Report
（report id `0x09`），两边都是 `0x55 - sum` 校验。
电量是命令 `0x04` 应答的 `body[5]/body[6]`，灯光全部在 EEPROM：
8 分区色表在 `0x2C`、灯效主控块在 `0xA0`、亮度在 `0x04`、速度在 `0x0A`。
EEPROM 读用命令 `0x08`（单包 ≤10 字节），前提是命令 `0x03` 报设备在线。
