#!/usr/bin/env python3
"""读取 VGN 外设电量（自动按 VID/PID 选择协议）。

用法:
  python3 vgn_battery.py            # 枚举全部 VGN 设备并逐个读电量
  python3 vgn_battery.py --list     # 只列设备
  python3 vgn_battery.py --vid 391D --pid 1001

注意：一次只能有一个程序打开 HID 设备，先退出 VGN VHUB 驱动。
"""
import argparse
import sys
import time

from vgnhid import devices, transport
from vgnhid import proto_ea, proto_fangge, proto_kc2, proto_ldms, proto_jc
from vgnhid import proto_kb_ry, proto_mn, proto_td, proto_ws, proto_beiying


def read_battery(rec):
    """返回 dict(protocol, battery, extra)。"""
    d = rec['vgn']
    proto = devices.PROTOCOL_BY_TYPE.get(d['type'])
    rid = d['report_id']
    ch = transport.HidChannel(rec['path'], rid)
    try:
        ch.drain()
        if proto == 'proto_ea':
            ch.send_report(proto_ea.cmd_online(rid), rid)
            time.sleep(0.05)
            ch.drain()
            ch.send_report(proto_ea.cmd_battery(rid), rid)
            for _ in range(20):
                r = ch.read(16, 50)
                if r:
                    p = proto_ea.parse_input(r, rid)
                    if p['cmd'] == proto_ea.CMD['BatteryLevel']:
                        return {'protocol': proto, **p}
            return {'protocol': proto, 'error': 'no battery report'}

        if proto == 'proto_fangge':
            ch.send_report(proto_fangge.get_config(), rid)
            for _ in range(20):
                r = ch.read(64, 50)
                if r:
                    p = proto_fangge.parse_input(r, rid)
                    if p['cmd'] == proto_fangge.CMD['GetUserMouseConfig']:
                        cfg = proto_fangge.parse_config(p['payload'])
                        return {'protocol': proto, **cfg}
            return {'protocol': proto, 'error': 'no config report'}

        if proto == 'proto_kc2':
            ch.send_report(proto_kc2.get_config(), proto_kc2.REPORT_CFG)
            for _ in range(20):
                r = ch.read(32, 50)
                if r and r[0] == proto_kc2.CMD['config']:
                    return {'protocol': proto, **proto_kc2.parse_config(r)}
            return {'protocol': proto, 'error': 'no config report'}

        if proto == 'proto_ldms':
            ch.send_report(proto_ldms.get_battery(), proto_ldms.REPORT_ID)
            for _ in range(20):
                r = ch.read(32, 50)
                if r:
                    p = proto_ldms.parse_input(r)
                    if 'battery' in p:
                        return {'protocol': proto, **p}
            return {'protocol': proto, 'error': 'no battery report'}

        if proto == 'proto_jc':
            ch.send_report(proto_jc.get_battery(), proto_jc.REPORT_ID)
            for _ in range(20):
                r = ch.read(64, 50)
                if r:
                    p = proto_jc.parse_input(r, proto_jc.REPORT_ID)
                    if p['cmd'] == proto_jc.CMD['GetBattery']:
                        return {'protocol': proto, **p}
            return {'protocol': proto, 'error': 'no battery report'}

        if proto == 'proto_kb_ry':
            ch.send_feature(proto_kb_ry.get_battery(0), rid)
            r = ch.get_feature(64, rid)
            return {'protocol': proto, **proto_kb_ry.parse_battery(r[1:])}

        if proto == 'proto_ws':
            # 输入报告含 reportId（hidapi 与 WebHID 不同），用 parse_input 统一去头：
            # raw = 04 00 00 1A 06 00 00 00 <level> → 去头后 d[2]==0x1A, payload[0]==level
            ch.send_report(proto_ws.get_battery(), proto_ws.REPORT_ID)
            for _ in range(20):
                r = ch.read(64, 50)
                if not r:
                    continue
                p = proto_ws.parse_input(r, proto_ws.REPORT_ID)
                if p['cmd'] == proto_ws.CMD['GetBatterLevel']:
                    return {'protocol': proto, 'level': p['battery']}
            return {'protocol': proto, 'error': 'no battery report'}

        if proto == 'proto_beiying':
            if rid == 9:
                ch.send_feature(proto_beiying.io_battery_frame(), 9)
                r = ch.get_feature(520, 9)
                return {'protocol': proto, 'level': r[8] if len(r) > 8 else None}
            ch.send_report(proto_beiying.co_battery_frame(), 19)
            for _ in range(20):
                r = ch.read(19, 50)
                if r and len(r) > 4:
                    return {'protocol': proto, 'level': r[4]}
            return {'protocol': proto, 'error': 'no battery report'}

        if proto == 'proto_td':
            ch.send_report(proto_td.get_battery(), proto_td.REPORT_ID)
            for _ in range(20):
                r = ch.read(64, 50)
                if r and r[0] == proto_td.CMD['GetBattery']:
                    return {'protocol': proto, **proto_td.parse_battery(r[7:])}
            return {'protocol': proto, 'error': 'no battery report'}

        if proto == 'proto_mn':
            for f in proto_mn.get_func(0):
                ch.send_report(f, proto_mn.REPORT_ID)
            r = ch.read(64, 200)
            return {'protocol': proto, 'raw': r.hex(' ') if r else None}

        return {'protocol': proto, 'error': 'protocol not implemented for battery'}
    finally:
        ch.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--list', action='store_true')
    ap.add_argument('--vid', type=lambda x: int(x, 0))
    ap.add_argument('--pid', type=lambda x: int(x, 0))
    a = ap.parse_args()

    found = transport.list_devices()
    if a.vid is not None:
        found = [f for f in found if f['vgn']['vid'] == a.vid]
    if a.pid is not None:
        found = [f for f in found if f['vgn']['pid'] == a.pid]

    if not found:
        print('没有匹配到 VGN 设备（检查 2.4G 接收器是否插好 / 驱动是否占用）')
        return 1

    for rec in found:
        d = rec['vgn']
        print(f"{d['vid']:04X}:{d['pid']:04X}  usage={d['usage_page']}/{d['usage']}  "
              f"rid={d['report_id']}  {'接收器' if d['receiver'] else '本体'}  "
              f"{d['name']}  -> {d['type']}")
        if a.list:
            continue
        try:
            print('   ', read_battery(rec))
        except Exception as e:
            print('    读取失败:', e)
    return 0


if __name__ == '__main__':
    sys.exit(main())
