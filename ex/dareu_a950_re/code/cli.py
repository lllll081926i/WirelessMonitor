#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""A950 命令行工具：默认只读（电量 / 灯光现状），写操作必须显式授权。

只读：
    python cli.py status                      # 电量 + 充电 + 在线位
    python cli.py battery --raw               # 打印原始 15 字节应答
    python cli.py light                       # 灯光现状（模式/颜色/亮度/分区）
    python cli.py light --raw                 # 附带每个地址的原始字节
    python cli.py dump --addr 0 --len 0x100 --out backup.bin
    python cli.py probe                       # 列 HID 集合与通道能力
    python cli.py frames                      # 不连设备，打印所有帧

写入（必须先备份，且显式 --allow-write）：
    python cli.py led --mode 4 --bright 8 --speed 5 --rgb 255,0,255 --allow-write
    python cli.py zones --color 255,0,0 --color 0,0,255 --allow-write
    python cli.py dpi 400 800 1600 3200 6400 --allow-write
    python cli.py write --addr 0x2C --file led.bin --allow-write
"""
from __future__ import annotations

import argparse
import sys

import dareu950 as d


def parse_rgb(s: str):
    parts = [int(x, 0) for x in s.replace('#', '').split(',')]
    if len(parts) != 3 or any(not 0 <= p <= 255 for p in parts):
        raise argparse.ArgumentTypeError('RGB 需要三个 0..255 的数，如 255,0,0')
    return tuple(parts)


def cmd_frames() -> int:
    print('电量查询   :', d.make_command(d.CMD_BATTERY).hex(' '))
    print('连接状态   :', d.make_command(d.CMD_CONNECT).hex(' '))
    print('握手       :', d.make_handshake().hex(' '))
    print('EEPROM 读  :', d.make_eeprom_read(0xA0, 7).hex(' '))
    print('LED 主控   :', d.encode_led_mode_packet(1, 8, 5, (255, 0, 0)).hex(' '))
    print('8 分区表   :', d.make_eeprom_write(d.EE_LED_RGB8,
          d.encode_led_table([(255, 0, 0)] * 8)).hex(' '))
    print('DPI 表     :', d.make_eeprom_write(d.EE_DPI_TABLE,
          d.encode_dpi_table([400, 800, 1600, 3200, 6400])).hex(' '))
    return 0


def cmd_probe() -> int:
    """列出 A950 的所有 HID 集合（只读，不做打开写入）。"""
    infos = d.A950._enumerate()
    if not infos:
        print('未枚举到 VID %#06x 的任何 HID 集合' % d.VENDOR_ID)
        return 1
    print('%-6s %-6s %-8s %s' % ('PID', 'usage', 'usage_page', '集合'))
    for i in infos:
        p = i['path']
        if isinstance(p, bytes):
            p = p.decode('utf-8', 'replace')
        tag = p.split('#')[-1].split('{')[0]
        mark = ''
        if i.get('usage_page') == d.USAGE_PAGE_CMD:
            mark = '  <- 命令下行 (17B Feature)'
        elif i.get('usage_page') == d.USAGE_PAGE_RESP:
            mark = '  <- 应答上行 (17B Input)'
        print('%04X  %-6d %#08x %s%s' % (i['product_id'], i.get('usage', -1),
                                         i.get('usage_page', 0), tag, mark))
    return 0


def main(argv=None) -> int:
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument('--bt', action='store_true', default=argparse.SUPPRESS,
                        help='优先尝试蓝牙 PID')
    common.add_argument('--allow-write', action='store_true',
                        default=argparse.SUPPRESS,
                        help='允许写入 EEPROM（会改鼠标持久配置，先 dump 备份）')

    ap = argparse.ArgumentParser(description='Dareu A950 控制工具（默认只读）',
                                 parents=[common])
    ap.set_defaults(bt=False, allow_write=False)
    sub = ap.add_subparsers(dest='cmd', required=True)

    sub.add_parser('status', help='电量 + 充电 + 在线位（只读）', parents=[common])

    p = sub.add_parser('battery', help='电量（只读）', parents=[common])
    p.add_argument('--raw', action='store_true', help='打印原始应答字节')

    p = sub.add_parser('light', help='灯光现状（只读）', parents=[common])
    p.add_argument('--raw', action='store_true', help='附带原始字节')
    p.add_argument('--no-zones', action='store_true', help='跳过分区色表')
    p.add_argument('--wait', type=float, default=0.0,
                   help='等待设备在线的最长秒数（EEPROM 读要求在线）')

    p = sub.add_parser('led', help='设置灯效主控参数（写）', parents=[common])
    p.add_argument('--mode', type=int, default=1,
                   help='1常亮 2呼吸 3流光 4霓虹 5跑马 6混彩呼吸 7关闭')
    p.add_argument('--bright', type=int, default=8, help='亮度档 0..10')
    p.add_argument('--speed', type=int, default=5, help='速度档 0..10')
    p.add_argument('--rgb', type=parse_rgb, default=(255, 0, 0))
    p.add_argument('--color-index', type=int, default=0)
    p.add_argument('--color2-index', type=int, default=0)

    p = sub.add_parser('onoff', help='灯光总开关（写）', parents=[common])
    p.add_argument('state', choices=['on', 'off'])

    p = sub.add_parser('zones', help='写 8 分区 RGB 色表（写）', parents=[common])
    p.add_argument('--color', type=parse_rgb, action='append', required=True,
                   help='可重复，最多 8 个，如 --color 255,0,0')

    p = sub.add_parser('dpi', help='写 DPI 档位表（写；需 --addr）', parents=[common])
    p.add_argument('values', type=int, nargs='+')
    p.add_argument('--addr', type=lambda x: int(x, 0), default=None,
                   help='DPI 表 EEPROM 地址（尚未确认，必须先 dump diff 得出）')

    p = sub.add_parser('dump', help='读回 EEPROM 保存成文件（只读）', parents=[common])
    p.add_argument('--addr', type=lambda x: int(x, 0), default=0)
    p.add_argument('--len', type=lambda x: int(x, 0), default=0x100)
    p.add_argument('--out', default='eeprom.bin')
    p.add_argument('--wait', type=float, default=0.0,
                   help='等待设备在线的最长秒数（EEPROM 读要求在线）')

    p = sub.add_parser('write', help='把文件写进 EEPROM（写）', parents=[common])
    p.add_argument('--addr', type=lambda x: int(x, 0), required=True)
    p.add_argument('--file', required=True)

    sub.add_parser('probe', help='列出 HID 集合与通道能力（只读）', parents=[common])
    sub.add_parser('frames', help='离线打印帧，不连设备', parents=[common])

    a = ap.parse_args(argv)

    if a.cmd == 'frames':
        return cmd_frames()
    if a.cmd == 'probe':
        return cmd_probe()

    writes = a.cmd in ('led', 'onoff', 'zones', 'dpi', 'write')
    if writes and not a.allow_write:
        print('拒绝执行：%s 会写 EEPROM。先 `python cli.py dump --addr 0 --len 0x100 '
              '--out backup.bin` 备份，再加 --allow-write。' % a.cmd, file=sys.stderr)
        return 2

    try:
        dev = d.A950.open(prefer='bt' if a.bt else None, allow_write=a.allow_write)
    except RuntimeError as e:
        print(str(e), file=sys.stderr)
        return 1

    print('已连接:', dev.transport, '（%s）' % ('可写' if dev.allow_write else '只读'))
    try:
        if a.cmd == 'status':
            st = dev.read_status()
            if st is None:
                print('读取失败：鼠标可能休眠。动一下鼠标再试。')
            else:
                print(st)
                if st.online is False:
                    print('注意：命令 0x03 报设备不在线（online=0），'
                          '此时的电量是接收器缓存值，EEPROM 读会被拒绝。')
        elif a.cmd == 'battery':
            body = dev.request(d.CMD_BATTERY)
            if body is None:
                print('读取失败（鼠标休眠？）')
            elif a.raw:
                print(body.hex(' '))
            else:
                print('%d%%  充电=%s' % (body[5], bool(body[6])))
        elif a.cmd == 'light':
            if a.wait and not dev.wait_online(a.wait):
                print('等待 %.0f 秒仍未在线；仍试一次 EEPROM 读。' % a.wait)
            light = dev.read_lighting(zones=not a.no_zones)
            print(light.describe())
            if a.raw:
                print('--- 原始字节')
                for k, v in light.raw.items():
                    if isinstance(v, (bytes, bytearray)):
                        print('  %-10s %s' % (k, bytes(v).hex(' ')))
                if not light.raw:
                    print('  （无数据）')
        elif a.cmd == 'led':
            dev.set_led(a.mode, a.bright, a.speed, a.rgb,
                        a.color_index, a.color2_index)
            print('已下发灯效参数')
        elif a.cmd == 'onoff':
            dev.set_led_onoff(a.state == 'on')
            print('灯光 ->', a.state)
        elif a.cmd == 'zones':
            try:
                dev.set_zones(a.color)
            except ValueError as e:
                print(str(e), file=sys.stderr)
                return 2
            print('已写 %d 个分区' % len(a.color))
        elif a.cmd == 'dpi':
            try:
                dev.set_dpi_table(a.values, addr=a.addr)
            except ValueError as e:
                print(str(e), file=sys.stderr)
                return 2
            print('已写 DPI 表 @ %#x: %s' % (a.addr, a.values))
        elif a.cmd == 'dump':
            if a.wait:
                dev.wait_online(a.wait)
            data = dev.read_eeprom(a.addr, a.len)
            if data is None:
                print('读失败：EEPROM 读需要设备在线（命令 0x03 的 online=1）。'
                      '动一下鼠标后重试。')
            else:
                with open(a.out, 'wb') as f:
                    f.write(data)
                print('已保存 %d 字节 -> %s' % (len(data), a.out))
        elif a.cmd == 'write':
            with open(a.file, 'rb') as f:
                blob = f.read()
            dev.write_eeprom(a.addr, blob)
            print('已写入 %d 字节 @ %#x' % (len(blob), a.addr))
    finally:
        dev.close()
    return 0


if __name__ == '__main__':
    sys.exit(main())
