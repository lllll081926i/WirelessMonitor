# evidence

| 文件 | 内容 |
|---|---|
| `readonly-probe.log` | **真机只读实测日志**：HID 集合枚举、电量 10 次、在线位、EEPROM 单包长度上限、关键地址快照、完整 0x0000..0x00FF 快照 |
| `eeprom_readonly.bin` | 真机 EEPROM 0x0000..0x00FF 只读快照（256 字节） |
| `frames.md` | 逐条帧证据（模拟器），含修正记录 |
| `verify.log` | `python 3_emu/verify_all.py` 的完整输出 |
| `oracle.log` | `python tests/test_oracle.py` 的输出 |
| `disasm/apply_profile_0x40FAD0.c` | ApplyProfile 的 angr 反编译 |
| `disasm/proto_0x447BE0.txt` | 命令层反汇编 |

## 重跑

```bash
# 真机只读（无风险，重写 readonly-probe.log 与 eeprom_readonly.bin）
python tests/probe_readonly.py

# 离线回归
python tests/test_frames.py
python tests/test_readonly_real.py

# 模拟器（需要 unicorn + pefile）
python 3_emu/verify_all.py
python tests/test_oracle.py
```

本机 Python 环境：`D:\miniforge\envs\vgn\python.exe`（已装 hidapi）。
