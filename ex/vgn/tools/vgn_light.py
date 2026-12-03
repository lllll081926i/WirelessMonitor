#!/usr/bin/env python3
"""调节 VGN 外设灯光（自动按 VID/PID 选择协议）。

用法示例:
  python3 vgn_light.py --list                       # 列出设备与协议
  python3 vgn_light.py --info                       # 读回当前灯效
  python3 vgn_light.py --mode 1 --color ff0000 --brightness 3 --speed 2
  python3 vgn_light.py --off                        # 关灯
  python3 vgn_light.py --dongle-rgb ff00ff --dongle-mode 1   # 接收器灯条

务必先退出 VGN VHUB，否则 HID 设备被独占。
"""
import argparse
import sys
import time

from vgnhid import devices, transport
from vgnhid import proto_ea, proto_kc2, proto_ldms, proto_jc, proto_kb_ry, proto_mn, proto_td, proto_ws, proto_beiying

HEX = lambda s: tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))


def pick(found, vid, pid):
    if vid is not None:
        found = [f for f in found if f['vgn']['vid'] == vid]
    if pid is not None:
        found = [f for f in found if f['vgn']['pid'] == pid]
    return found


def do_ea(rec, a):
    d = rec['vgn']
    rid = d['report_id']
    ch = transport.HidChannel(rec['path'], rid)
    try:
        ch.drain()
        if a.info or a.mode is None and a.color is None and not a.off:
            for addr in (proto_ea.FLASH['Light'], proto_ea.FLASH['DPIEffectMode']):
                ch.send_report(proto_ea.cmd_read_flash(addr, 10, rid), rid)
                time.sleep(0.05)
                for _ in range(10):
                    r = ch.read(16, 50)
                    if r:
                        print('  ', proto_ea.parse_input(r, rid))
                        break
            return
        if a.off:
            ch.send_report(proto_ea.cmd_write_value(proto_ea.FLASH['Light'] + 7, 0, rid), rid)
            print('  已关灯 (Flash 167 = 0)')
            return
        mode = a.mode if a.mode is not None else 2   # Xs 表：2=静态
        rgb = HEX(a.color) if a.color else (255, 0, 0)
        ch.send_report(proto_ea.cmd_set_light(mode, *rgb, a.speed, a.brightness, rid), rid)
        print(f'  已设置灯效 mode={mode} rgb={rgb} speed={a.speed} bri={a.brightness}')
    finally:
        ch.close()


def do_kc2(rec, a):
    d = rec['vgn']
    print('  vgn-kc2 只提供接收器指示灯，灯效走驱动私有页；本工具给出发送骨架：')
    ch = transport.HidChannel(rec['path'], proto_kc2.REPORT_CFG)
    try:
        ch.send_report(proto_kc2.get_config(), proto_kc2.REPORT_CFG)
        for _ in range(10):
            r = ch.read(32, 60)
            if r:
                print('  ', proto_kc2.parse_config(r))
                break
    finally:
        ch.close()


def do_jc(rec, a):
    d = rec['vgn']
    ch = transport.HidChannel(rec['path'], proto_jc.REPORT_ID)
    try:
        ch.drain()
        if a.off:
            ch.send_report(proto_jc.frame(proto_jc.CMD['SetLedMode'], bytes([0])), 0)
            print('  已发送关灯 (SetLedMode=0)')
        elif a.mode is not None:
            rgb = HEX(a.color) if a.color else (255, 0, 0)
            payload = bytes([a.mode, a.brightness, a.speed, 0, *rgb])
            ch.send_report(proto_jc.frame(proto_jc.CMD['SetLedMode'], payload), 0)
            print(f'  已发送 SetLedMode mode={a.mode} rgb={rgb}')
        else:
            print('  yongjiaxin 需要先读 profile 再改；用 --mode 指定灯效模式即可')
    finally:
        ch.close()


def do_kb_ry(rec, a):
    d = rec['vgn']
    rid = d['report_id']
    ch = transport.HidChannel(rec['path'], rid)
    try:
        if a.info or (a.mode is None and not a.off):
            ch.send_feature(proto_kb_ry.get_main_light(), rid)
            r = ch.get_feature(64, rid)
            print('  ', proto_kb_ry.parse_main_light(r[1:9]))
            return
        if a.off:
            ch.send_feature(proto_kb_ry.set_main_light(0, 0, 0, 0, 7, (0, 0, 0)), rid)
            print('  已关主灯')
            return
        rgb = HEX(a.color) if a.color else (255, 0, 0)
        f = proto_kb_ry.set_main_light(0, a.mode, proto_kb_ry.next_speed_byte(a.speed),
                                       a.brightness * 25, 7 if a.chroma else 0, rgb)
        ch.send_feature(f, rid)
        print(f'  已设置主灯 mode={a.mode} rgb={rgb} speed={a.speed} bri={a.brightness}')
    finally:
        ch.close()


def do_mn(rec, a):
    ch = transport.HidChannel(rec['path'], proto_mn.REPORT_ID)
    try:
        if a.info or (a.mode is None and not a.off):
            for f in proto_mn.get_func(0):
                ch.send_report(f, 0)
                time.sleep(0.08)
            r = ch.read(64, 300)
            if r:
                print('  raw:', r[:16].hex(' '))
            return
        print('  arbit(mn) 需先完整读 64B funcBuf 再回写；本工具未提供 mn 的回写路径，'
              '请按 docs/07 §5 自行先读后写（写入前务必备份功能块）。')
    finally:
        ch.close()


def read_func_block(ch, timeout=200, tries=5):
    """读 48 字节功能块（2 包 × 24B）。单次读常因设备忙返回空帧，必须重试并校验。"""
    buf = b''
    for f in proto_ws.get_function_info():
        got = None
        for _ in range(tries):
            ch.send_report(f, proto_ws.REPORT_ID)
            for _ in range(5):
                r = ch.read(64, timeout)
                if not r:
                    continue
                p = proto_ws.parse_input(r, proto_ws.REPORT_ID)
                if p['cmd'] == proto_ws.CMD['GetFunctionInformation'] and len(p['payload']) >= 24:
                    got = p['payload'][:24]
                    break
            if got:
                break
        if not got:
            raise RuntimeError('读取功能块失败（设备忙或已休眠）')
        buf += got
    return buf


def do_ws(rec, a):
    """weisheng：读 48 字节功能块 -> 改灯效字段 -> 两包写回 -> 回读校验。"""
    d = rec['vgn']
    ch = transport.HidChannel(rec['path'], proto_ws.REPORT_ID)
    try:
        buf = read_func_block(ch)
        if a.info or (a.mode is None and not a.off):
            print('  ', proto_ws.parse_function_info(buf))
            return
        rgb = HEX(a.color) if a.color else (255, 0, 0)
        new = proto_ws.set_light(buf, mode=(0 if a.off else a.mode),
                                 luminance=a.brightness, speed=None,
                                 chroma=a.chroma, rgb=rgb, off=a.off)
        for f in proto_ws.set_function_info(new):
            ch.send_report(f, proto_ws.REPORT_ID)
            time.sleep(0.05)
        time.sleep(0.3)
        got = read_func_block(ch)
        diff = [i for i in range(48) if got[i] != new[i]]
        if diff:
            print('  写入后回读不一致，差异字节:', diff)
            print('  写入:', new.hex(' '))
            print('  读回:', got.hex(' '))
            return
        print('  已写入并校验通过', proto_ws.parse_function_info(got))
    finally:
        ch.close()


def do_beiying(rec, a):
    """beiying：读 520B profile 页 -> 改灯效 -> 整页写回。"""
    d = rec['vgn']
    rid = d['report_id']
    ch = transport.HidChannel(rec['path'], rid)
    try:
        if rid == 9:
            ch.send_feature(proto_beiying.page_prefix(), rid)
            page = ch.get_feature(520, rid)[7:7 + 512]
        else:
            ch.send_report(bytes([68, 1, 0, 0, 0, 0, 0]) + b'\x00' * 12, rid)
            r = ch.read(19, 300)
            page = (r or b'')[:512]
        if a.info or (a.mode is None and not a.off):
            print('  ', proto_beiying.parse_light_from_page(page))
            return
        new = proto_beiying.set_light_in_page(
            page, mode=(0 if a.off else a.mode), luminance_ui=a.brightness,
            speed_ui=a.speed, chroma=a.chroma)
        if rid == 9:
            ch.send_feature(proto_beiying.profile_frame(new), rid)
        else:
            for pkt in proto_beiying.co_profile_packets(new):
                ch.send_report(pkt, rid)
                time.sleep(0.03)
        print('  已写入灯效', proto_beiying.parse_light_from_page(new))
    finally:
        ch.close()


HANDLERS = {
    'proto_ws': do_ws,
    'proto_beiying': do_beiying,
    'proto_ea': do_ea,
    'proto_kc2': do_kc2,
    'proto_jc': do_jc,
    'proto_kb_ry': do_kb_ry,
    'proto_mn': do_mn,
}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--list', action='store_true')
    ap.add_argument('--info', action='store_true')
    ap.add_argument('--vid', type=lambda x: int(x, 0))
    ap.add_argument('--pid', type=lambda x: int(x, 0))
    ap.add_argument('--mode', type=int, help='灯效模式号（鼠标见 data/light_modes_all.json 的 Xs；键盘见 docs/05）')
    ap.add_argument('--color', help='6 位十六进制，如 ff0000')
    ap.add_argument('--brightness', type=int, default=3, help='1..5')
    ap.add_argument('--speed', type=int, default=2, help='1..4')
    ap.add_argument('--chroma', action='store_true', help='幻彩（随机色）')
    ap.add_argument('--off', action='store_true')
    ap.add_argument('--dongle-rgb', help='接收器灯条颜色 6 位 hex')
    ap.add_argument('--dongle-mode', type=int, default=1)
    a = ap.parse_args()

    found = pick(transport.list_devices(), a.vid, a.pid)
    if not found:
        print('没有匹配到 VGN 设备（先退出 VGN VHUB）')
        return 1

    for rec in found:
        d = rec['vgn']
        proto = devices.PROTOCOL_BY_TYPE.get(d['type'])
        print(f"{d['vid']:04X}:{d['pid']:04X} rid={d['report_id']} {d['name']} [{d['type']} -> {proto}]")
        if a.list:
            continue
        if a.dongle_rgb:
            rid = d['report_id']
            ch = transport.HidChannel(rec['path'], rid)
            try:
                rgb = HEX(a.dongle_rgb)
                ch.send_report(proto_ea.cmd_dongle_rgb(a.dongle_mode, *rgb, report_id=rid), rid)
                print('  已设置接收器灯条', rgb)
            finally:
                ch.close()
            continue
        h = HANDLERS.get(proto)
        if not h:
            print('  该协议家族的灯效接口尚未在此 CLI 中实现，见 docs/05_灯光控制.md')
            continue
        try:
            h(rec, a)
        except Exception as e:
            print('  失败:', e)
    return 0


if __name__ == '__main__':
    sys.exit(main())
