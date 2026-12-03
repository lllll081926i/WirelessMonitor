#!/usr/bin/env python3
"""
灯光控制脚本：读写 C3 灯光（HSV + 模式 + 亮度 + 速度）。

模式语义（界面值 -> 协议值，逆向自 lightingFeature）：
    0 关闭     -> 0 Disabled
    1 跟随电量 -> 5 FollowBattery
    2 单色     -> 1 SingleColor
    3 呼吸     -> 2 Breathing
    4 彩虹     -> 3 Rainbow

灯光帧载荷（9 字节，挂在 0x27 Light 指令下）：
    [0] type        2 = 彩色灯
    [1] index       0 左灯 / 1 右灯 / 255 全部
    [2] mode        协议层 LightMode
    [3:5] hue       u16LE, 0..359
    [5] saturation  0..100
    [6] value       0..100
    [7] brightness  0..4  (= 界面百分比 / 25)
    [8] speed       0..255

用法：
    python3 scripts/light.py --get
    python3 scripts/light.py --mode 2 --hue 200 --sat 100 --val 100 --bright 100
    python3 scripts/light.py --mode 4 --bright 60 --speed 120
    python3 scripts/light.py --mode 0                 # 关灯
    python3 scripts/light.py --rgb 255 0 0            # 用 RGB 指定单色
    python3 scripts/light.py --dump                   # 抓 0xF6 灯珠实际颜色
"""

from __future__ import annotations

import argparse
import colorsys
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from gamesir import c3_hid, c3_protocol as proto  # noqa: E402


def rgb_to_hsv(r: int, g: int, b: int):
    h, s, v = colorsys.rgb_to_hsv(r / 255.0, g / 255.0, b / 255.0)
    return round(h * 360) % 360, round(s * 100), round(v * 100)


def print_state(st: proto.LightState) -> None:
    r, g, b = st.rgb()
    ui = proto.PROTOCOL_TO_UI.get(st.mode, st.mode)
    names = {0: "关闭", 1: "跟随电量", 2: "单色", 3: "呼吸", 4: "彩虹"}
    print(f"  模式      : {st.mode} ({names.get(ui, '?')})  [界面值 {ui}]")
    print(f"  灯位 index: {st.index} (0 左 / 1 右 / 255 全部)")
    print(f"  HSV       : H{st.hue} S{st.saturation} V{st.value}")
    print(f"  RGB≈      : ({r}, {g}, {b})  #{r:02X}{g:02X}{b:02X}")
    print(f"  亮度      : {st.brightness}/4  ({st.brightness_percent}%)")
    print(f"  速度      : {st.speed}/255")


def main() -> int:
    ap = argparse.ArgumentParser(description="GameSir C3 灯光控制")
    ap.add_argument("--path", help="HID path")
    ap.add_argument("--get", action="store_true", help="读当前灯光")
    ap.add_argument("--dump", action="store_true",
                    help="开 RawReport 并抓 0xF6 灯珠上报（验证实际输出颜色）")
    ap.add_argument("--mode", type=int, choices=[0, 1, 2, 3, 4], help="0关 1跟电量 2单色 3呼吸 4彩虹")
    ap.add_argument("--hue", type=int, help="色相 0..359")
    ap.add_argument("--sat", type=int, help="饱和度 0..100")
    ap.add_argument("--val", type=int, help="明度 0..100")
    ap.add_argument("--rgb", nargs=3, type=int, metavar=("R", "G", "B"),
                    help="用 RGB 指定颜色，内部转 HSV")
    ap.add_argument("--bright", type=int, help="亮度百分比 0..100（内部 /25 取整 0..4）")
    ap.add_argument("--speed", type=int, help="速度 0..255")
    ap.add_argument("--index", type=int, default=255, help="0 左 1 右 255 全部")
    ap.add_argument("--json", action="store_true", help="JSON 输出")
    args = ap.parse_args()

    try:
        paths = [args.path] if args.path else c3_hid.find_c3_paths()
    except ImportError:
        print("缺少 hidapi 绑定：pip install hid", file=sys.stderr)
        return 2
    if not paths:
        print("未找到 C3 配置接口，先跑 scripts/discover.py", file=sys.stderr)
        return 1

    with c3_hid.C3Channel(paths[0]) as ch:
        if args.get or (args.mode is None and args.rgb is None and not args.dump):
            st = ch.get_light()
            if args.json:
                print(json.dumps(st.__dict__, ensure_ascii=False, indent=2))
            else:
                print("当前灯光：")
                print_state(st)

        if args.dump:
            ch.set_raw_report(1)
            print("已开启 RawReport，抓 2 秒 0xF6/0xF4 上报…")
            frames = ch.drain_input_reports(2.0)
            for f in frames:
                if f.command == proto.Cmd.RgbColorReport:
                    print(f"  灯珠 {f.rgb_num} 颗: {f.leds}")

        if args.mode is not None or args.rgb is not None:
            base = ch.get_light()  # 先读，未指定字段沿用设备当前值
            hue, sat, val = base.hue, base.saturation, base.value
            if args.rgb:
                hue, sat, val = rgb_to_hsv(*args.rgb)
                if args.mode is None:
                    args.mode = 2
            if args.hue is not None:
                hue = args.hue
            if args.sat is not None:
                sat = args.sat
            if args.val is not None:
                val = args.val
            bright_pct = args.bright if args.bright is not None else base.brightness_percent
            new = proto.light_from_ui(
                mode_ui=args.mode if args.mode is not None else proto.PROTOCOL_TO_UI.get(base.mode, 2),
                hue=hue, saturation=sat, value=val,
                brightness_percent=bright_pct,
                speed=args.speed if args.speed is not None else base.speed,
                index=args.index,
            )
            frame = proto.build_light_write(new)
            print(f"发送灯光帧: {frame[:1 + frame[3]].hex()}")
            got = ch.set_light(new)
            print("设备回读：")
            print_state(got)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
