#!/usr/bin/env python3
"""
读取 GameSir C3 电量（核心脚本）。

原理（逆向自 GameSir Connect 1.17.5）：
    发 64 字节私有帧 [00 20 00 04 24] 到 usagePage=0xFF7A 的 HID 接口，
    设备回一条 0x20 命令帧，载荷第 18 字节就是电量百分比（0..100），
    第 19 字节是 USB/充电在位标志。

用法：
    python3 scripts/read_battery.py               # 读一次
    python3 scripts/read_battery.py --watch 5     # 每 5 秒读一次
    python3 scripts/read_battery.py --json        # JSON 输出（给第三方程序调用）
    python3 scripts/read_battery.py --path /dev/hidraw3
    python3 scripts/read_battery.py --all         # 所有 C3 接口逐个读
    python3 scripts/read_battery.py --field battery   # 只要数字，方便 shell 用

退出码：
    0 成功
    1 没找到设备
    2 通信失败/超时
"""

from __future__ import annotations

import argparse
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from gamesir import c3_hid, c3_protocol  # noqa: E402


def read_one(path, timeout_ms: int) -> dict:
    with c3_hid.C3Channel(path, timeout_ms=timeout_ms) as ch:
        info = ch.get_base_info()
        dongle = None
        try:
            dongle = ch.get_dongle_version()
        except Exception:
            pass
        dev = next((d for d in c3_hid.enumerate_devices()
                    if d["path"] == path), None)
        return {
            "path": path if isinstance(path, str) else path.decode("utf-8", "replace"),
            "model": dev["model"] if dev else "unknown",
            "link": dev["link"] if dev else "unknown",
            "battery": info.battery,
            "charging": info.charging,
            "usb_connected": info.usb_connected,
            "mac": info.mac_str,
            "firmware": info.firmware_str,
            "firmware_raw": info.firmware_version,
            "protocol_version": info.protocol_version,
            "hardware_version": info.hardware_version,
            "bluetooth_version": info.bluetooth_version,
            "device_id": info.device_id,
            "build_date": f"{info.date_year:04d}-{info.date_month:02d}-{info.date_day:02d}",
            "dongle_version": dongle,
            "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        }


def main() -> int:
    ap = argparse.ArgumentParser(description="读取 GameSir C3 电量")
    ap.add_argument("--path", help="指定 HID path（默认自动找 0xFF7A 接口）")
    ap.add_argument("--watch", type=float, metavar="SEC", help="循环读取，间隔秒数")
    ap.add_argument("--json", action="store_true", help="JSON 输出")
    ap.add_argument("--field", choices=["battery", "charging", "mac", "firmware"],
                    help="只输出单个字段（纯文本，便于脚本取值）")
    ap.add_argument("--all", action="store_true", help="读取所有 C3 配置接口")
    ap.add_argument("--timeout", type=int, default=c3_protocol.REQUEST_TIMEOUT_MS,
                    help="单次请求超时毫秒，默认 1800")
    args = ap.parse_args()

    if args.path:
        paths = [args.path]
    else:
        try:
            paths = c3_hid.find_c3_paths()
        except ImportError:
            print("缺少 hidapi 绑定：pip install hid", file=sys.stderr)
            return 2

    if not paths:
        msg = ("未找到 C3 配置接口 (VID 0x3537, usagePage 0xFF7A)。\n"
               "排查：\n"
               "  1) 手柄用 USB 线直连，或插好 2.4G 接收器；\n"
               "  2) 退出 GameSir Connect（它会独占设备）；\n"
               "  3) 运行 python3 scripts/discover.py 看接口列表；\n"
               "  4) 蓝牙模式下设备不走这套 HID 协议，见 docs/03_connection_modes.md。")
        print(msg, file=sys.stderr)
        return 1

    if args.all:
        targets = paths
    else:
        targets = paths[:1]

    rc = 0
    while True:
        results = []
        for p in targets:
            try:
                results.append(read_one(p, args.timeout))
            except TimeoutError as e:
                print(f"[超时] {p}: {e}", file=sys.stderr)
                rc = 2
            except Exception as e:
                print(f"[失败] {p}: {type(e).__name__}: {e}", file=sys.stderr)
                rc = 2

        if results:
            if args.field:
                for r in results:
                    print(r[args.field])
            elif args.json:
                print(json.dumps(results if args.all else results[0],
                                 indent=2, ensure_ascii=False))
            else:
                for r in results:
                    state = "充电/USB" if r["charging"] else "电池"
                    print(f"{r['model']} [{r['link']}] {r['path']}")
                    print(f"  电量     : {r['battery']}%  ({state})")
                    print(f"  MAC      : {r['mac']}")
                    print(f"  固件     : {r['firmware']}  (raw 0x{r['firmware_raw']:04X})")
                    if r["dongle_version"] is not None:
                        print(f"  接收器   : 0x{r['dongle_version']:04X}")
                    print(f"  出厂/构建: {r['build_date']}")
                    print(f"  协议版本 : {r['protocol_version']}")

        if not args.watch:
            break
        time.sleep(max(0.2, args.watch))

    return rc


if __name__ == "__main__":
    raise SystemExit(main())
