#!/usr/bin/env python3
"""从 data/device_table.json 生成鼠标/键盘分表文档。"""
import json
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.join(ROOT, 'data', 'device_table.json')
DOCS = os.path.join(ROOT, 'docs')

PROTO = {
    'vgn-king': 'proto_fangge (rid 32)', 'vgn-y2': 'proto_ea (rid 8)',
    'vgn-f1-pm': 'proto_ea (rid 8)', 'vgn-kc2': 'proto_kc2 (rid 179/181)',
    'vgn-ldMs': 'proto_ldms (rid 160)', 'vgn-ry-mouse': 'proto_jd (feature)',
    'vgn-byMs': 'bytech SDK', 'yongjiaxin': 'proto_jc (rid 0, 0x55)',
    'yjxkeyboard': 'proto_td (rid 240)', 'arbit': 'proto_mn (rid 0, 0x55)',
    'beiying': 'proto_beiying (rid 9/19)', 'weisheng': 'proto_ws (rid 4)',
    'rongyuan': 'proto_kb_ry (feature 0)', 'flash75': 'sparklink v1',
    'flashextreme': 'sparklink v2', 'bykeyboard': 'bytech SDK (bl)',
}


def table(items, title, path):
    out = [f'# {title}\n\n',
           '| VID | PID | usagePage | usage | reportId | 接收器 | 家族 | 协议实现 | 产品名 |\n',
           '|---|---|---|---|---|---|---|---|---|\n']
    seen = set()
    for d in sorted(items, key=lambda x: (x['vendorId'], x['productId'])):
        key = (d['vendorId'], d['productId'], d.get('receiver', False), d.get('usagePage'))
        if key in seen:
            continue
        seen.add(key)
        up = d.get('usagePage', 0)
        fam = d.get('customDeviceType', '')
        out.append(f"| {d['vendorId']:04X} | {d['productId']:04X} | {up} (0x{up:04X}) | "
                   f"{d.get('usage', 0)} | {d.get('reportId', 0)} | "
                   f"{'是' if d.get('receiver') else '否'} | {fam} | {PROTO.get(fam, '?')} | "
                   f"{d.get('productName') or '—'} |\n")
    open(path, 'w').write(''.join(out))
    print(path, len(out) - 3)


def main():
    devs = json.load(open(DATA, encoding='utf-8'))
    mice = [d for d in devs if d.get('customDeviceController') == 'deviceMouse']
    kbs = [d for d in devs if d.get('customDeviceController') == 'deviceKeyboard']
    table(mice, '02a · 鼠标设备表（VID/PID/usagePage/reportId）',
          os.path.join(DOCS, '02a_设备表_鼠标.md'))
    table(kbs, '02b · 键盘设备表（VID/PID/usagePage/reportId）',
          os.path.join(DOCS, '02b_设备表_键盘.md'))


if __name__ == '__main__':
    main()
