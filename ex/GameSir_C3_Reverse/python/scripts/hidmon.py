#!/usr/bin/env python3
"""
原始报文工具：直接给设备发任意 C3 帧、抓设备上报。
用来给第三方软件做对照验证，或探索新指令。

用法：
    # 1) 读电量：直接发 20 00 04 24
    python3 scripts/hidmon.py --send "20000424"

    # 2) 只听 5 秒所有输入报告（含 0xF4 实时键值 / 0xF6 灯珠）
    python3 scripts/hidmon.py --listen 5

    # 3) 按命令名发送（自动算长度和校验）
    python3 scripts/hidmon.py --cmd BaseInfo --action Query

    # 4) 打印所有候选帧（不做 IO），对照文档里的报文表
    python3 scripts/hidmon.py --dry-run

参数说明：
    --send 传的是「命令+动作+长度+载荷+校验」的十六进制，不带前导 report id。
    脚本会自动补 0x00 report id 并补齐到 64 字节后再写。
"""

from __future__ import annotations

import argparse
import os
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from gamesir import c3_hid, c3_protocol as proto  # noqa: E402

CMD_NAMES = {v: k for k, v in vars(proto.Cmd).items() if not k.startswith("_")}
ACT_NAMES = {0: "Query/Notify", 1: "Write", 2: "Reset/SelectProfile", 3: "Test", 4: "StopRecording"}

DRY_RUN_TABLE = [
    ("读基础信息/电量", proto.build_baseinfo_query()),
    ("心跳", proto.build_heartbeat()),
    ("读灯光", proto.build_light_query()),
    ("写灯光(单色全灯, 红)", proto.build_light_write(
        proto.light_from_ui(2, 0, 100, 100, 100, 128, 255))),
    ("复位灯光", proto.build_light_reset()),
    ("读接收器版本", proto.build_dongle_version_query()),
    ("开私有输入报告", proto.build_raw_report(1)),
    ("关私有输入报告", proto.build_raw_report(0)),
]


def parse_send_hex(s: str) -> bytes:
    raw = bytes.fromhex(s.replace(" ", "").replace(":", ""))
    if len(raw) < 3:
        raise ValueError("帧太短，至少要 3 字节 (cmd, action, length)")
    length = raw[2]
    if len(raw) < length:
        # 补 0 到声明长度，校验位重算
        body = raw[:length - 1].ljust(length - 1, b"\x00")
        raw = body + bytes([sum(body) & 0xFF])
    return raw


def main() -> int:
    ap = argparse.ArgumentParser(description="C3 原始报文收发工具")
    ap.add_argument("--path")
    ap.add_argument("--send", help="十六进制帧（不含前导 report id）")
    ap.add_argument("--cmd", help=f"命令名或数字，如 BaseInfo / 0x20；可选 {', '.join(sorted(set(CMD_NAMES.values())))}")
    ap.add_argument("--action", default="Query", help="动作名或数字，默认 Query(0)")
    ap.add_argument("--payload", default="", help="载荷十六进制")
    ap.add_argument("--listen", type=float, metavar="SEC", help="只听，不发送")
    ap.add_argument("--timeout", type=int, default=2000, help="等响应毫秒")
    ap.add_argument("--dry-run", action="store_true", help="只打印标准报文，不连设备")
    args = ap.parse_args()

    if args.dry_run:
        print("标准 C3 报文（发给 HID 的完整字节，含 report id 0x00）：\n")
        for name, frame in DRY_RUN_TABLE:
            body = frame[:1 + frame[3]]
            print(f"{name:<22} {body.hex(' ').upper()}   ({len(body)} B)")
        print("\n注：只显示到校验位为止，实际写入时补 0 到 65 字节 (report id + 64)。")
        return 0

    try:
        paths = [args.path] if args.path else c3_hid.find_c3_paths()
    except ImportError:
        print("缺少 hidapi 绑定：pip install hid", file=sys.stderr)
        return 2
    if not paths:
        print("未找到 C3 配置接口（先跑 scripts/discover.py）", file=sys.stderr)
        return 1

    with c3_hid.C3Channel(paths[0], timeout_ms=args.timeout,
                          log=lambda tag, h: print(f"  {tag} {h}")) as ch:
        if args.listen is not None:
            print(f"监听 {args.listen}s …")
            for f in ch.drain_input_reports(args.listen):
                cname = CMD_NAMES.get(f.command, hex(f.command))
                print(f"  {cname:<22} kind={f.kind:<16} {f.raw.hex()}")
                if f.kind == "inputReport":
                    print(f"      {f.input}")
                elif f.kind == "rgbReport":
                    print(f"      leds={f.leds}")
            return 0

        if args.send:
            frame = parse_send_hex(args.send)
            cmd, act = frame[0], frame[1]
        elif args.cmd:
            cmd = (int(args.cmd, 0) if args.cmd.lower().startswith("0x") or args.cmd.isdigit()
                   else getattr(proto.Cmd, args.cmd))
            act = (int(args.action, 0) if args.action.isdigit()
                   else getattr(proto.Action, args.action))
            frame = proto.encode_frame(cmd, act, bytes.fromhex(args.payload))
        else:
            ap.error("需要 --send / --cmd / --listen / --dry-run 之一")
            return 2

        print(f"发送 cmd=0x{cmd:02X} action=0x{act:02X} payload={frame[3:frame[2]-1].hex()}")
        resp = ch.request_any(cmd, act, frame[3:frame[2] - 1])
        print(f"响应 {resp}")
        if resp.data:
            print(f"  载荷: {resp.data.hex(' ').upper()}")
        if cmd == proto.Cmd.BaseInfo:
            print(f"  解析: {proto.decode_baseinfo(resp.data)}")
        elif cmd == proto.Cmd.Light:
            print(f"  解析: {proto.decode_light(resp.data)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
