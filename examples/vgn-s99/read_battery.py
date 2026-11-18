#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""VGN S99 无线键盘（weisheng 家族）：只读电量。

依赖：pip install hidapi

用法：
    python read_battery.py           # 读一次电量
    python read_battery.py --raw     # 附带原始帧
    python read_battery.py --list    # 只列 HID 集合，不发任何命令

协议要点（详见 README.md）：
    通道      Output Report, report id 4, 命令帧 7 字节
    请求      00 00 1A 06 00 00 00        （GetBatterLevel = 26）
    应答      04 00 00 1A 06 00 00 00 4F  →  raw[3]==0x1A 是命令回显，raw[8] 是电量
    休眠      全部命令回 raw[3]==0xFF，按一下键盘再试
"""

from __future__ import annotations

import argparse
import sys
import time

VID = 0x320F
PID_DONGLE = 0x5088
PID_WIRED = 0x5055

USAGE_PAGE = 0xFF1C
USAGE = 146

REPORT_ID = 4
CMD_GET_BATTERY = 26
STATUS_FAIL = 0xFF


def enumerate_devices():
    import hid

    return list(hid.enumerate(VID, 0))


def find_channel(rows):
    """挑出能收发厂商命令的那个集合；有线优先。"""
    candidates = [
        d
        for d in rows
        if d.get("usage_page") == USAGE_PAGE and d.get("usage") == USAGE
    ]
    if not candidates:
        return None
    candidates.sort(key=lambda d: 0 if d.get("product_id") == PID_WIRED else 1)
    return candidates[0]


def list_devices() -> int:
    rows = enumerate_devices()
    if not rows:
        print(f"未找到 VID 0x{VID:04X} 的设备。", file=sys.stderr)
        print("  确认 2.4G 接收器已插好，或键盘已用 USB-C 线连接。", file=sys.stderr)
        return 1
    print(f"VID 0x{VID:04X} 下共 {len(rows)} 个 HID 集合：\n")
    for d in rows:
        up = d.get("usage_page") or 0
        us = d.get("usage") or 0
        pid = d.get("product_id") or 0
        tag = ""
        if up == USAGE_PAGE and us == USAGE:
            tag = "  <== 能收发厂商命令"
        print(
            f"  pid=0x{pid:04X} if={d.get('interface_number')} "
            f"usagePage=0x{up:04X} usage=0x{us:02X}{tag}"
        )
    return 0


def parse_input(raw: bytes):
    """返回 (命令号, 电量)；不是电量应答返回 None。"""
    if not raw:
        return None
    # hidapi 的 read() 含 report id，先去掉
    data = raw[1:] if raw[0] == REPORT_ID else raw
    if len(data) <= 7:
        return None
    if data[2] != CMD_GET_BATTERY:
        return None
    return data[2], data[7]


def main() -> int:
    ap = argparse.ArgumentParser(description="VGN S99 只读电量")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--raw", action="store_true")
    args = ap.parse_args()

    if args.list:
        return list_devices()

    import hid

    ch_row = find_channel(enumerate_devices())
    if ch_row is None:
        print("没有找到 usage_page 0xFF1C/146 的集合。", file=sys.stderr)
        print("  1) 退出厂商驱动软件（它会独占该接口）", file=sys.stderr)
        print("  2) 确认键盘不是处于休眠状态", file=sys.stderr)
        return 1

    # 用 write() 走 Output Report（这条通道没有 Feature）
    dev = hid.device()
    dev.open_path(ch_row["path"])
    try:
        dev.set_nonblocking(1)
        while dev.read(64):
            pass
        dev.set_nonblocking(0)

        frame = bytes([0, 0, CMD_GET_BATTERY, 6, 0, 0, 0])
        dev.write(bytes([REPORT_ID]) + frame)

        deadline = time.time() + 1.0
        level = None
        raw_hex = ""
        while time.time() < deadline:
            remain = max(1, int((deadline - time.time()) * 1000))
            raw = dev.read(64, remain)
            if not raw:
                continue
            raw = bytes(raw)
            parsed = parse_input(raw)
            if parsed is None:
                continue
            _cmd, value = parsed
            if value == STATUS_FAIL:
                print("键盘休眠中（固件回 0xFF）。按一下键盘任意键后重试。", file=sys.stderr)
                return 2
            level = value
            raw_hex = raw[:16].hex(" ")
            break

        if level is None:
            print("无应答（键盘可能正在休眠）。", file=sys.stderr)
            return 1

        wired = ch_row.get("product_id") == PID_WIRED
        print(f"电量     : {level}%")
        print(f"连接     : {'USB 有线' if wired else '2.4G 接收器'}")
        # 该家族电量帧没有充电位，只能按连接方式推断
        print(f"充电     : {'是（有线通道）' if wired else '否（无线通道，协议无充电位）'}")
        if args.raw:
            print(f"原始帧   : {raw_hex}")
    finally:
        dev.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
