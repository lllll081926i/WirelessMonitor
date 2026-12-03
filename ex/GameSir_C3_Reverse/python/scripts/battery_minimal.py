#!/usr/bin/env python3
"""
【单文件版】读 GameSir C3 电量 —— 不依赖本仓库任何模块，复制走就能用。

只有两个外部依赖：
    pip install hid          # hidapi 的 Python 绑定

用法：
    python3 battery_minimal.py
    python3 battery_minimal.py --json
    python3 battery_minimal.py --watch 10

协议（逆向自 GameSir Connect 1.17.5）：
    写 65 字节: 00 20 00 04 24 + 60 x 00
    读 64 字节: 剥掉可选的前导 0x00 → [0]=0x20 指令, [2]=length,
                校验 = sum(frame[0:length-1]) & 0xFF
                电量 = frame[3 + 18] = frame[21]   (0..100)
                USB  = frame[3 + 19] = frame[22]   (1=USB/充电在位)
"""

import argparse
import json
import sys
import time

VID = 0x3537
USAGE_PAGE = 0xFF7A      # 65402，厂商配置接口
USAGE = 0x0001
CMD_BASEINFO = 0x20
TIMEOUT_MS = 1800


def find_device():
    """按 usagePage 找 C3 配置接口。不认 pid —— 有线/2.4G/蓝牙都用这个判据。"""
    import hid
    for d in hid.enumerate(VID, 0):
        if d.get("usage_page") == USAGE_PAGE and d.get("usage") == USAGE:
            return d
    return None


def build_query():
    frame = bytearray(64)
    frame[0] = CMD_BASEINFO
    frame[1] = 0x00
    frame[2] = 0x04
    frame[3] = (CMD_BASEINFO + 0x00 + 0x04) & 0xFF     # 0x24
    return bytes([0x00]) + bytes(frame)                # 65 字节


def read_battery(timeout_ms=TIMEOUT_MS):
    import hid
    dev_info = find_device()
    if dev_info is None:
        raise RuntimeError("未找到 C3 配置接口 (usagePage=0xFF7A)。"
                           "请确认手柄已连接且 GameSir Connect 已退出。")

    dev = hid.device()
    dev.open_path(dev_info["path"])
    try:
        dev.write(list(build_query()))
        deadline = time.time() + timeout_ms / 1000.0
        while time.time() < deadline:
            raw = dev.read(64, max(1, int((deadline - time.time()) * 1000)))
            if not raw:
                continue
            b = bytes(raw)
            if b[0] == 0x00 and len(b) > 1 and b[1] == CMD_BASEINFO:
                b = b[1:]                              # 剥 report id
            if b[0] != CMD_BASEINFO:
                continue                               # 不是电量响应
            length = b[2]
            if length < 4 or length > len(b):
                continue
            if (sum(b[:length - 1]) & 0xFF) != b[length - 1]:
                continue                               # 校验失败
            payload = b[3:length - 1]
            if len(payload) < 20:
                continue
            return {
                "battery": payload[18],
                "charging": payload[19] != 0,
                "mac": ":".join(f"{x:02X}" for x in payload[0:6]),
                "firmware_raw": int.from_bytes(payload[10:12], "little"),
                "product_id": dev_info["product_id"],
                "path": dev_info["path"] if isinstance(dev_info["path"], str)
                        else dev_info["path"].decode("utf-8", "replace"),
            }
        raise TimeoutError("设备无响应（%d ms）" % timeout_ms)
    finally:
        dev.close()


def fmt_fw(v):
    nibbles = [(v >> s) & 0xF for s in (12, 8, 4, 0)]
    if any(n > 9 for n in nibbles):
        return "0.00"
    return f"{nibbles[0] * 10 + nibbles[1]}.{nibbles[2] * 10 + nibbles[3]:02d}"


def main():
    ap = argparse.ArgumentParser(description="读 GameSir C3 电量（单文件版）")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--watch", type=float, metavar="SEC")
    ap.add_argument("--field", choices=["battery", "charging", "mac", "firmware"])
    args = ap.parse_args()

    try:
        while True:
            r = read_battery()
            r["firmware"] = fmt_fw(r["firmware_raw"])

            if args.field == "battery":
                print(r["battery"])
            elif args.field == "charging":
                print(int(r["charging"]))
            elif args.field == "mac":
                print(r["mac"])
            elif args.field == "firmware":
                print(r["firmware"])
            elif args.json:
                print(json.dumps(r, indent=2, ensure_ascii=False))
            else:
                link = {0x10ED: "USB 有线", 0x10EF: "2.4G 接收器"}.get(
                    r["product_id"], f"pid 0x{r['product_id']:04X}")
                print(f"电量   : {r['battery']}%")
                print(f"状态   : {'USB/充电在位' if r['charging'] else '电池供电'}")
                print(f"连接   : {link}")
                print(f"MAC    : {r['mac']}")
                print(f"固件   : {r['firmware']}")

            if not args.watch:
                return 0
            time.sleep(max(0.2, args.watch))
    except Exception as e:
        print(f"错误: {e}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
