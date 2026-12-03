#!/usr/bin/env python3
"""
蓝牙（BLE GATT）读电量：标准 Battery Service 0x180F / 0x2A19。

适用场景：
    C3/N3S 在蓝牙模式下，如果 HID 接口没有暴露 usagePage=0xFF7A 的厂商构造，
    就走这条路 —— 读标准 GATT 电量特征值（1 字节 uint8，0..100 %）。

依赖：
    pip install bleak

用法：
    python3 scripts/bt_gatt_battery.py --scan
    python3 scripts/bt_gatt_battery.py --address AA:BB:CC:DD:EE:FF
    python3 scripts/bt_gatt_battery.py --name C3 --notify 30
    python3 scripts/bt_gatt_battery.py --address ... --json
"""

from __future__ import annotations

import argparse
import asyncio
import json
import sys
import time

BATTERY_SERVICE = "0000180f-0000-1000-8000-00805f9b34fb"
BATTERY_LEVEL_CHAR = "00002a19-0000-1000-8000-00805f9b34fb"

KEYWORD_HINTS = ("gamesir", "cyclone", "c3", "n3s", "xbox wireless", "controller")


async def scan(show_all: bool = False, timeout: float = 12.0):
    from bleak import BleakScanner

    print(f"扫描 BLE {timeout:.0f} 秒…（手柄需进入配对模式）")
    devices = await BleakScanner.discover(timeout=timeout, return_adv=True)

    rows = []
    for addr, (dev, adv) in devices.items():
        name = dev.name or adv.local_name or ""
        has_batt = BATTERY_SERVICE in [u.lower() for u in (adv.service_uuids or [])]
        interesting = has_batt or any(k in name.lower() for k in KEYWORD_HINTS)
        if show_all or interesting:
            rows.append({
                "address": addr,
                "name": name,
                "rssi": adv.rssi,
                "has_battery_service": has_batt,
                "services": adv.service_uuids or [],
            })

    rows.sort(key=lambda r: (not r["has_battery_service"], -r["rssi"]))
    if not rows:
        print("没扫到相关设备。")
        print("可能原因：1) 手柄没进配对模式；2) 已被系统配对并占用；3) 蓝牙适配器不可用。")
        print("加 --all 可以看到全部 BLE 设备。")
        return rows

    print(f"\n发现 {len(rows)} 个候选：\n")
    for r in rows:
        mark = "★ 有电量服务" if r["has_battery_service"] else "  "
        print(f"{mark} {r['name'] or '(无名)':<26} {r['address']}  RSSI={r['rssi']} dBm")
        if r["services"]:
            print(f"      services: {', '.join(r['services'][:6])}"
                  f"{' …' if len(r['services']) > 6 else ''}")
    print("\n用 --address 指定地址再跑一次即可读电量。")
    return rows


async def read_battery(address: str, notify_seconds: float = 0.0,
                       as_json: bool = False) -> int:
    from bleak import BleakClient

    print(f"连接 {address} …")
    async with BleakClient(address, timeout=20.0) as client:
        if not client.is_connected:
            print("连接失败。", file=sys.stderr)
            return 2

        services = [s.uuid.lower() for s in client.services]
        if BATTERY_SERVICE not in services:
            print("该设备没有标准 Battery Service (0x180F)。", file=sys.stderr)
            print("现有的 service：", file=sys.stderr)
            for s in client.services:
                print(f"  {s.uuid}  {s.description}", file=sys.stderr)
            print("\n说明：这个固件没有实现 BLE 标准电量上报。"
                  "请尝试 HID 路线：scripts/read_battery.py", file=sys.stderr)
            return 3

        try:
            raw = await client.read_gatt_char(BATTERY_LEVEL_CHAR)
            level = raw[0] if raw else None
        except Exception as e:
            print(f"读 0x2A19 失败: {e}", file=sys.stderr)
            return 2

        result = {
            "address": address,
            "battery": level,
            "source": "BLE GATT 0x2A19",
            "timestamp": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        }
        if as_json:
            print(json.dumps(result, indent=2, ensure_ascii=False))
        else:
            print(f"电量: {level}%   (来源: BLE GATT Battery Level)")

        if notify_seconds > 0:
            print(f"\n订阅电量通知 {notify_seconds:.0f} 秒…（手柄充放电时会推送）")

            def _cb(_char, data: bytearray):
                v = data[0] if data else None
                print(f"  [{time.strftime('%H:%M:%S')}] 电量通知: {v}%")

            try:
                await client.start_notify(BATTERY_LEVEL_CHAR, _cb)
                await asyncio.sleep(notify_seconds)
                await client.stop_notify(BATTERY_LEVEL_CHAR)
            except Exception as e:
                print(f"订阅通知失败（不影响一次性读数）: {e}", file=sys.stderr)
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="BLE GATT 读 GameSir 手柄电量")
    ap.add_argument("--scan", action="store_true", help="扫描附近的 BLE 设备")
    ap.add_argument("--all", action="store_true", help="扫描时显示所有设备（不过滤）")
    ap.add_argument("--address", help="BLE 地址 / UUID（Windows 上是 MAC 或 64 位 GUID）")
    ap.add_argument("--name", help="按名字模糊匹配（需先扫描）")
    ap.add_argument("--notify", type=float, default=0.0, metavar="SEC",
                    help="订阅电量通知若干秒")
    ap.add_argument("--timeout", type=float, default=12.0, help="扫描时长")
    ap.add_argument("--json", action="store_true", help="JSON 输出")
    args = ap.parse_args()

    try:
        import bleak  # noqa: F401
    except ImportError:
        print("需要 bleak：pip install bleak", file=sys.stderr)
        return 2

    if args.scan or (not args.address and not args.name):
        rows = asyncio.run(scan(show_all=args.all, timeout=args.timeout))
        return 0 if rows else 1

    address = args.address
    if not address and args.name:
        rows = asyncio.run(scan(show_all=False, timeout=args.timeout))
        kw = args.name.lower()
        match = [r for r in rows if kw in (r["name"] or "").lower()]
        if not match:
            print(f"没找到名字含 '{args.name}' 的设备。", file=sys.stderr)
            return 1
        address = match[0]["address"]
        print(f"选中: {match[0]['name']} {address}")

    return asyncio.run(read_battery(address, args.notify, args.json))


if __name__ == "__main__":
    raise SystemExit(main())
