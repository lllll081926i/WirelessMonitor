#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""达尔优 A950 无线鼠标：只读电量。

依赖：pip install hidapi

用法：
    python read_battery.py           # 读一次电量与在线位
    python read_battery.py --raw     # 附带原始帧
    python read_battery.py --list    # 只列 HID 集合，不发任何命令

协议要点（详见 README.md）：
    命令通道   usage_page 0xFF02, 17 字节 Feature Report, report id 0x08
    应答通道   usage_page 0xFF01, 17 字节 Input   Report, report id 0x09
    校验       chk = (0x55 - sum(frame[0..15])) & 0xFF
    电量       cmd 0x04 → body[5] = 电量, body[6] = 充电标志
    在线位     cmd 0x03 → body[5] = 1 表示在线
"""

from __future__ import annotations

import argparse
import sys
import time

VID = 0x260D
PID_24G = 0x1074
PID_WIRED = 0x1084

USAGE_PAGE_CMD = 0xFF02
USAGE_PAGE_RESP = 0xFF01

REPORT_ID = 0x08
RESP_REPORT_ID = 0x09
REPORT_LEN = 17
CHECK_BASE = 0x55

CMD_CONNECT = 0x03
CMD_BATTERY = 0x04


def checksum(frame: bytes) -> int:
    return (CHECK_BASE - sum(frame[:16])) & 0xFF


def build_frame(payload: bytes) -> bytes:
    body = bytes(payload)[:15].ljust(15, b"\x00")
    frame = bytes([REPORT_ID]) + body
    return frame + bytes([checksum(frame)])


def parse_response(raw: bytes):
    """解析上行 input report，返回 15 字节 body；校验失败返回 None。"""
    if len(raw) < REPORT_LEN:
        return None
    frame = bytes(raw[:REPORT_LEN])
    if frame[0] == RESP_REPORT_ID and checksum(frame) == frame[16]:
        return frame[1:16]
    # 个别平台会剥掉 report id（15 字节 body + 1 字节校验）
    if checksum(raw[:16]) == raw[15] and raw[0] != REPORT_ID:
        return bytes(raw[:15])
    return None


def enumerate_devices():
    import hid

    rows = list(hid.enumerate(VID, 0))
    return rows


def list_devices() -> int:
    rows = enumerate_devices()
    if not rows:
        print(f"未找到 VID 0x{VID:04X} 的设备。", file=sys.stderr)
        print("  确认 2.4G 接收器已插好，或鼠标已用 USB 线连接。", file=sys.stderr)
        return 1
    print(f"VID 0x{VID:04X} 下共 {len(rows)} 个 HID 集合：\n")
    for d in rows:
        up = d.get("usage_page") or 0
        us = d.get("usage") or 0
        tag = ""
        if up == USAGE_PAGE_CMD:
            tag = "  <== 命令下行"
        elif up == USAGE_PAGE_RESP:
            tag = "  <== 应答上行"
        print(
            f"  pid=0x{d['product_id']:04X} if={d.get('interface_number')} "
            f"usagePage=0x{up:04X} usage=0x{us:02X}{tag}"
        )
    return 0


def transact(tx, rx, payload: bytes, timeout: float = 0.4):
    cmd = payload[0]
    frame = build_frame(payload)
    # 丢掉积压的旧应答
    rx.set_nonblocking(1)
    while rx.read(64):
        pass
    rx.set_nonblocking(0)

    tx.send_feature_report(frame)
    deadline = time.time() + timeout
    while time.time() < deadline:
        remain = max(1, int((deadline - time.time()) * 1000))
        raw = rx.read(64, remain)
        if not raw:
            continue
        body = parse_response(bytes(raw))
        if body is not None and body[0] == cmd:
            return body
    return None


def main() -> int:
    ap = argparse.ArgumentParser(description="达尔优 A950 只读电量")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--raw", action="store_true")
    args = ap.parse_args()

    if args.list:
        return list_devices()

    import hid

    rows = enumerate_devices()
    cmd_row = next((d for d in rows if d.get("usage_page") == USAGE_PAGE_CMD), None)
    resp_row = next((d for d in rows if d.get("usage_page") == USAGE_PAGE_RESP), None)
    if cmd_row is None or resp_row is None:
        print("没有找到命令(0xFF02)或应答(0xFF01)集合。", file=sys.stderr)
        print("  1) 鼠标休眠时 0x08 完全静默，先动一下鼠标", file=sys.stderr)
        print("  2) 官方驱动退出后再试", file=sys.stderr)
        return 1

    tx = hid.device()
    tx.open_path(cmd_row["path"])
    rx = hid.device()
    rx.open_path(resp_row["path"])
    try:
        body = transact(tx, rx, bytes([CMD_BATTERY]))
        if body is None:
            print("电量查询无应答（鼠标可能正在休眠）。", file=sys.stderr)
            return 1
        level = body[5]
        charging = body[6] != 0

        online = None
        body3 = transact(tx, rx, bytes([CMD_CONNECT]), timeout=0.25)
        if body3 is not None:
            online = body3[5] != 0

        print(f"电量     : {level}%")
        print(f"充电     : {'是' if charging else '否'}")
        if online is not None:
            print(f"在线     : {'是' if online else '否（休眠，读数为缓存值）'}")
        if args.raw:
            print(f"原始 body: {body.hex(' ')}")
            if body3 is not None:
                print(f"在线 body: {body3.hex(' ')}")
    finally:
        tx.close()
        rx.close()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
