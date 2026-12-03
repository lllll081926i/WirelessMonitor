#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""GameSir 超新星手柄（Super Nova / T4NPro）：只读电量。

依赖：pip install hidapi

用法：
    python read_battery.py           # 读一次电量
    python read_battery.py --raw     # 附带原始帧
    python read_battery.py --list    # 只列 HID 集合，不发任何命令

协议要点（详见 README.md）：
    接口      usagePage 0xFFA0, usage 1
    请求      07 03 0A 01 + 28×00        （32 字节，[len][cmd][sub]，无校验和）
    应答      06 0E 0A 01 <11B 结构体>   →  电量 = 整帧 [13]
    噪声      空闲时每秒约 290 帧 06 00 00 …，必须三条件一起筛
"""

from __future__ import annotations

import argparse
import sys
import time

VID = 0x3537
USAGE_PAGE = 0xFFA0
USAGE = 1

REPORT_ID_OUT = 0x07
REPORT_ID_IN = 0x06

CMD_DEVICE_INFO = 0x0A
SUB_BUILTIN = 0x01

OUT_LEN = 32


def enumerate_devices():
    import hid

    return list(hid.enumerate(VID, 0))


def find_channel(rows):
    for d in rows:
        if d.get("usage_page") == USAGE_PAGE and d.get("usage") == USAGE:
            return d
    return None


def list_devices() -> int:
    rows = enumerate_devices()
    if not rows:
        print(f"未找到 VID 0x{VID:04X} 的设备。", file=sys.stderr)
        print("  1) 确认接收器已插入、手柄已开机", file=sys.stderr)
        print("  2) 确认手柄处于 XInput 模式（Mode 灯绿色）", file=sys.stderr)
        return 1
    print(f"VID 0x{VID:04X} 下共 {len(rows)} 个 HID 集合：\n")
    hit = False
    for d in rows:
        up = d.get("usage_page") or 0
        us = d.get("usage") or 0
        pid = d.get("product_id") or 0
        tag = ""
        if up == USAGE_PAGE and us == USAGE:
            tag = "  <== 配置通道（带电量的那个）"
            hit = True
        print(
            f"  pid=0x{pid:04X} if={d.get('interface_number')} "
            f"usagePage=0x{up:04X} usage=0x{us:02X}{tag}"
        )
    if not hit:
        print("\n没有 0xFFA0 接口。检查项：", file=sys.stderr)
        print("  - 手柄是否处于 DS4 / Switch 模式（此时无厂商通道）", file=sys.stderr)
        print("  - 退出 GameSir Connect（它可能独占该接口）", file=sys.stderr)
    return 0


def build_request() -> bytes:
    """32 字节请求：07 03 0A 01 + 28×00。"""
    buf = bytearray(OUT_LEN)
    buf[0] = REPORT_ID_OUT  # output report id
    buf[1] = 3              # len（含自身）
    buf[2] = CMD_DEVICE_INFO
    buf[3] = SUB_BUILTIN
    return bytes(buf)


def is_device_info_reply(raw: bytes) -> bool:
    """三条件一起筛，否则会把空闲噪声帧当成数据。"""
    return (
        len(raw) >= 14
        and raw[0] == REPORT_ID_IN
        and raw[2] == CMD_DEVICE_INFO
        and raw[3] == SUB_BUILTIN
    )


def main() -> int:
    ap = argparse.ArgumentParser(description="GameSir 超新星手柄 只读电量")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--raw", action="store_true")
    args = ap.parse_args()

    if args.list:
        return list_devices()

    import hid

    row = find_channel(enumerate_devices())
    if row is None:
        print("没有找到 usagePage 0xFFA0 的配置通道。", file=sys.stderr)
        print("  手柄可能已关机，或不在 XInput 模式。", file=sys.stderr)
        return 1

    dev = hid.device()
    dev.open_path(row["path"])
    try:
        dev.set_nonblocking(1)
        while dev.read(64):
            pass
        dev.set_nonblocking(0)

        dev.write(build_request())

        deadline = time.time() + 1.8
        while time.time() < deadline:
            remain = max(1, int((deadline - time.time()) * 1000))
            raw = dev.read(64, remain)
            if not raw:
                continue
            raw = bytes(raw)
            if not is_device_info_reply(raw):
                continue

            raw_battery = raw[13]
            charging = raw_battery == 255
            level = 100 if raw_battery > 100 else raw_battery
            fw = (raw[5] << 8) | raw[6]
            mac = ":".join(f"{b:02X}" for b in raw[7:13])

            if charging:
                print("电量     : 充电中（固件不回具体百分比）")
            else:
                print(f"电量     : {level}%")
            print(f"充电     : {'是' if charging else '否'}")
            print(f"MAC      : {mac}")
            print(f"固件     : {fw:04X}")
            print(f"设备 id  : {raw[4]}   type={raw[14]}")
            if args.raw:
                print(f"原始帧   : {raw[:16].hex(' ')}")
                print(f"电量字节 : raw[13] = 0x{raw_battery:02X} = {raw_battery}")
            return 0

        print("设备无响应（手柄可能已休眠或关机）。", file=sys.stderr)
        return 1
    finally:
        dev.close()


if __name__ == "__main__":
    raise SystemExit(main())
