#!/usr/bin/env python3
"""
列出系统中所有 GameSir HID 接口，标出哪个是 C3 控制/配置接口。

用法：
    python3 scripts/discover.py
    python3 scripts/discover.py --json

判据（逆向自 main.js + sapjoyuniapis DLL）：
    VID 0x3537, usagePage 0xFF7A(65402), usage 0x0001
    有线  pid 0x10ED(4333)   2.4G pid 0x10EF(4335)
"""

import argparse
import json
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from gamesir import c3_hid  # noqa: E402


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", action="store_true", help="以 JSON 输出")
    ap.add_argument("--all", action="store_true",
                    help="包含非 C3 配置接口的其它 GameSir 接口（默认只显示全部并标记）")
    args = ap.parse_args()

    try:
        devs = c3_hid.enumerate_devices(include_all_gamesir=True)
    except Exception as e:
        print(f"hidapi 枚举失败: {e}", file=sys.stderr)
        print("提示：需要 pip install hid", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(devs, indent=2, ensure_ascii=False, default=str))
        return 0

    if not devs:
        print("未找到 GameSir (VID 0x3537) 设备。")
        print("检查：1) 手柄是否用 USB 线直连或插着 2.4G 接收器"
              "  2) 是否被 GameSir Connect 独占（先退出该程序）")
        return 1

    print(f"共 {len(devs)} 个 GameSir HID 接口：\n")
    for d in devs:
        mark = "★ C3 配置接口" if d["is_c3_config_interface"] else "  "
        print(f"{mark} {d['model']:<16} link={d['link']:<8} "
              f"vid=0x{d['vendor_id']:04X} pid=0x{d['product_id']:04X} "
              f"if={d['interface']} usagePage=0x{(d['usage_page'] or 0):04X} "
              f"usage=0x{(d['usage'] or 0):04X}")
        print(f"      path={d['path']}")
        print(f"      product={d['product']!r} serial={d['serial']!r}")
    n = sum(1 for d in devs if d["is_c3_config_interface"])
    print(f"\n可用的 C3 配置接口数量: {n}")
    if n == 0:
        print("提示：若手柄已连接但没出现 ★ 行，说明当前连接模式不是 C3 协议模式"
              "（例如蓝牙模式，见 docs/03_connection_modes.md）。")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
