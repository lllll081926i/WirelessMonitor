#!/usr/bin/env python3
"""被动抓取 VGN 设备 HID 报文（用来对照官方驱动行为）。

用法:
  python3 vgn_sniff.py                 # 抓所有 VGN 设备
  python3 vgn_sniff.py --vid 391D --pid 1001 -o out.log
  python3 vgn_sniff.py --replay dump.bin --vid 391D --pid 1001 --rid 8

注意：HID 设备一般只允许一个进程打开。若要观察官方驱动的行为，
     请在 Linux 下用 `usbmon` 或 Windows 下用 USBPcap + Wireshark 旁路抓包；
     本脚本适用于"我们自己发命令并记录应答"的场景。
"""
import argparse
import sys
import time

from vgnhid import devices, transport


def sniff(a):
    found = transport.list_devices()
    if a.vid is not None:
        found = [f for f in found if f['vgn']['vid'] == a.vid]
    if a.pid is not None:
        found = [f for f in found if f['vgn']['pid'] == a.pid]
    if not found:
        print('没有匹配设备')
        return 1
    for rec in found:
        d = rec['vgn']
        print(f"attach {d['vid']:04X}:{d['pid']:04X} rid={d['report_id']} {rec['path']}")
        ch = transport.HidChannel(rec['path'], d['report_id'])
        t0 = time.time()
        try:
            while time.time() - t0 < a.seconds:
                r = ch.read(64, 200)
                if r:
                    line = f"{time.time():.3f} IN  {len(r):3d}  {r.hex(' ')}"
                    print(line)
                    if a.out:
                        open(a.out, 'a').write(line + '\n')
        except KeyboardInterrupt:
            pass
        finally:
            ch.close()
    return 0


def replay(a):
    data = open(a.replay, 'rb').read()
    found = transport.list_devices()
    if a.vid is not None:
        found = [f for f in found if f['vgn']['vid'] == a.vid]
    if a.pid is not None:
        found = [f for f in found if f['vgn']['pid'] == a.pid]
    if not found:
        print('没有匹配设备')
        return 1
    rec = found[0]
    ch = transport.HidChannel(rec['path'], a.rid)
    try:
        ch.send_report(data[1:], a.rid)
        print('sent', data.hex(' '))
        for _ in range(10):
            r = ch.read(64, 100)
            if r:
                print('rx', r.hex(' '))
    finally:
        ch.close()
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--vid', type=lambda x: int(x, 0))
    ap.add_argument('--pid', type=lambda x: int(x, 0))
    ap.add_argument('-o', '--out')
    ap.add_argument('--seconds', type=float, default=30)
    ap.add_argument('--replay', help='原始帧文件（首字节为 reportId）')
    ap.add_argument('--rid', type=lambda x: int(x, 0), default=8)
    a = ap.parse_args()
    return replay(a) if a.replay else sniff(a)


if __name__ == '__main__':
    sys.exit(main())
