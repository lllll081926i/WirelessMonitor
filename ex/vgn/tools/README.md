# tools · 使用说明

全部为 Python 3.9+，仅依赖 `hidapi`（`pip install hidapi`）。

| 文件 | 作用 |
|---|---|
| `vgnhid/` | ★ 协议库，可直接 import |
| `vgn_battery.py` | 读电量（自动按 VID/PID 选协议） |
| `vgn_light.py` | 调灯（主灯/侧灯/接收器灯） |
| `vgn_repair_ws.py` | ★ weisheng 系键盘（S99/V98Pro/VXE75…）功能块诊断与修复，带写入回读校验 |
| `vgn_dump_flash.py` | 导出鼠标 256B Flash 镜像并解析（`da` 家族） |
| `vgn_sniff.py` | 抓报文 / 重放单帧 |
| `vgn_probe_ws.py` | ★ weisheng 系键盘全量**只读**体检（电量/版本/功能块/逐键/通道反证），结构上不可能写入 |
| `vgn_repair_ws.py` | ★ weisheng 系键盘功能块诊断与修复，写入后逐字节回读校验 |
| `selftest.py` | 不需要设备的自检（31 项） |
| `extract_classes.py` `dump_frames.py` `build_enums.py` `extract_device_table.py` | 逆向辅助（从美化后的 JS 抽结构化数据） |
| `gen_device_doc.py` `gen_enum_doc.py` | 生成文档 |

> 逆向辅助脚本（`extract_classes.py` / `dump_frames.py` / `build_enums.py`）需要 `raw/pretty/` 下的美化 JS。
> 当前仓库该目录只有一个 0 字节占位文件，脚本会明确打印“跳过（源文件不存在）”而不是静默产出空数据。
> 要重新生成 `data/*.json`，先按 `repro_all.sh` 从安装包重跑解包与美化。详见 `docs/15` §9.8。
| `repro_all.sh` | 从安装包一键复现全部 |

## 常见用法

```bash
python3 selftest.py                       # 先自检
python3 vgn_battery.py --list             # 列设备（含协议家族与 reportId）
python3 vgn_battery.py                    # 读电量
python3 vgn_light.py --info               # 读当前灯效
python3 vgn_light.py --mode 2 --color ff0000 --brightness 3 --speed 2   # 鼠标静态红
python3 vgn_dump_flash.py -o flash.bin    # 备份整个 Flash
```

## 在别的程序里用

```python
import sys; sys.path.insert(0, '/path/to/vgn_hub_re/tools')
from vgnhid import transport, devices, proto_ea

for rec in transport.list_devices():
    print(rec['vgn']['vid'], rec['vgn']['pid'], rec['vgn']['type'])
```

## 注意

- 一次只能一个进程打开 HID 设备 → 先退出 VGN VHUB。
- 写 Flash 前先 `vgn_dump_flash.py` 备份。
- 键盘类改灯必须先读整块再改（见 `docs/07`）。
- **weisheng 系键盘（`proto_ws`）改配置前，先用 `vgn_repair_ws.py --read` 存一份 48 字节功能块**。
  功能块里 `dormancy=[0,0]`、`report_rate=0` 等非法值会让灯效熄灭、2.4G 通道失去响应；
  一旦写坏，用 `vgn_repair_ws.py --preset original` 写回已知正确值即可恢复。该工具每次写入都会回读逐字节校验。
