#!/usr/bin/env python3
"""导出鼠标 Flash 256 字节镜像（`da` 家族，reportId 8），并解析成可读表格。

用法:
  python3 vgn_dump_flash.py                 # 自动找第一台 da 家族设备
  python3 vgn_dump_flash.py --vid 3554 --pid F511 -o flash.bin
"""
import argparse
import json
import sys

from vgnhid import devices, transport, proto_ea

FIELDS = [
    ('ReportRate', 0, 1), ('maxDpiStage', 2, 1), ('CurrentDPI', 4, 1),
    ('XSpindown', 6, 1), ('YSpindown', 8, 1), ('LOD', 10, 1),
    ('DPIValue0..', 12, 4), ('DPIColor0..', 44, 4),
    ('DPIEffectMode', 76, 1), ('DPIEffectBrightness', 78, 1),
    ('DPIEffectSpeed', 80, 1), ('DPIEffectState', 82, 1),
    ('RGB_block', 84, 4), ('RGBEffect', 88, 1), ('RGBSpeed', 90, 1),
    ('RGBBright', 92, 1), ('LightSave', 94, 1),
    ('KeyFunction0', 96, 4), ('Light', 160, 7), ('LightEnable', 167, 1),
    ('DebounceTime', 169, 1), ('MotionSync', 171, 1), ('SleepTime', 173, 1),
    ('Angle', 175, 1), ('Ripple', 177, 1), ('MovingOffLight', 179, 1),
    ('PerformanceState', 181, 1), ('Performance', 183, 1), ('SensorMode', 185, 1),
    ('RFTXTime', 187, 1), ('AngleTune', 189, 1), ('AngleTuneState', 191, 1),
    ('SensorFPS20K', 225, 1), ('WheelDebounce', 227, 2), ('DebounceRelease', 229, 2),
]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--vid', type=lambda x: int(x, 0))
    ap.add_argument('--pid', type=lambda x: int(x, 0))
    ap.add_argument('-o', '--out', default='flash.bin')
    a = ap.parse_args()

    found = transport.list_devices()
    if a.vid is not None:
        found = [f for f in found if f['vgn']['vid'] == a.vid]
    if a.pid is not None:
        found = [f for f in found if f['vgn']['pid'] == a.pid]
    found = [f for f in found if f['vgn']['type'] in ('vgn-y2', 'vgn-f1-pm')]
    if not found:
        print('没有匹配的 da 家族设备（vgn-y2 / vgn-f1-pm）')
        return 1

    rec = found[0]
    d = rec['vgn']
    rid = d['report_id']
    ch = transport.HidChannel(rec['path'], rid)
    flash = bytearray(b'\xff' * 256)
    try:
        ch.drain()
        for addr in range(0, 256, 10):
            ch.send_report(proto_ea.cmd_read_flash(addr, 10, rid), rid)
            for _ in range(6):
                r = ch.read(16, 100)
                if not r:
                    continue
                p = proto_ea.parse_input(r, rid)
                if p['cmd'] == proto_ea.CMD['ReadFlashData'] and p.get('addr') == addr:
                    n = p['length']
                    flash[addr:addr + n] = p['data'][:n]
                    break
    finally:
        ch.close()

    open(a.out, 'wb').write(flash)
    print('saved', a.out)
    for name, off, ln in FIELDS:
        print(f'  {off:4d}  {name:22s} {flash[off:off + ln].hex(" ")}')

    light = proto_ea.light_frame_from_flash(flash)
    print('\nlight:', json.dumps(light, ensure_ascii=False))
    return 0


if __name__ == '__main__':
    sys.exit(main())
