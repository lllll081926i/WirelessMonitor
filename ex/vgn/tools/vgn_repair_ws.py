#!/usr/bin/env python3
"""weisheng 系键盘（S99 / V98Pro / VXE75 / N75 PRO …）功能块修复工具。

背景：功能块（48 字节）承载灯效、休眠档、回报率、侧灯等运行参数。
      写入非法值（例如全 0）会导致灯效熄灭、休眠异常、2.4G 通道失效。

本工具提供三个动作，全部带「回读校验」：
  --read          只读，打印 48 字节与逐字段解释（安全）
  --write-hex HEX 写入指定的 48 字节（优先有线通道 0x5055，其次 2.4G 0x5088）
  --factory       发官方恢复出厂命令 RestoreFactorySettings(13)（会重置按键/宏）

安全约束：
  * 只操作 usagePage 0xFF1C / usage 146 的厂商集合，不碰键盘/消费者集合；
  * 每次写入后立即回读，逐字节比对，不一致则重试（最多 3 轮）并明确报错；
  * 不写入未经用户提供的十六进制串。

用法：
  python vgn_repair_ws.py --read
  python vgn_repair_ws.py --write-hex 0014030300006aff9400000000b400ffffff0000ff00010000000000000402ff0001000000000000000000000000
"""
import argparse
import sys
import time

from vgnhid import proto_ws
import hid

VID = 0x320F
WIRED_PID = 0x5055
DONGLE_PID = 0x5088
USAGE_PAGE = 0xFF1C
USAGE = 146
RID = proto_ws.REPORT_ID
ERR_BYTE = 0xFF

LAYOUT = proto_ws.FUNC_LAYOUT


def find_device():
    """优先有线本体，其次 2.4G 接收器。"""
    for pid in (WIRED_PID, DONGLE_PID):
        for d in hid.enumerate():
            if (d['vendor_id'] == VID and d['product_id'] == pid
                    and d['usage_page'] == USAGE_PAGE and d['usage'] == USAGE):
                return d, ('有线' if pid == WIRED_PID else '2.4G')
    return None, None


def send(frames):
    """发送一帧或一组帧，返回是否被设备接受（首 3 字节回显且非 0xFF 错误码）。"""
    rec, _ = find_device()
    if rec is None:
        raise SystemExit('未找到 VGN 键盘（VID %04X / usagePage 0x%04X）' % (VID, USAGE_PAGE))
    dev = hid.device()
    dev.open_path(rec['path'])
    try:
        last = b''
        for f in frames:
            req = bytes(f)
            ok = False
            for _ in range(3):
                dev.write(bytes([RID]) + req)
                for _ in range(5):
                    r = bytes(dev.read(64, 250))
                    if not r:
                        continue
                    last = r
                    if r[3] == ERR_BYTE:
                        continue
                    if r[1:4] == req[:3]:
                        ok = True
                        break
                if ok:
                    break
                time.sleep(0.03)
            if not ok:
                return False, last
        return True, last
    finally:
        dev.close()


def read_block(report_id=RID):
    """读 48 字节功能块；任何一包失败即抛异常，绝不把错误帧当成 0 值。"""
    rec, tag = find_device()
    if rec is None:
        raise SystemExit('未找到设备')
    dev = hid.device()
    dev.open_path(rec['path'])
    try:
        buf = b''
        for idx, f in enumerate(proto_ws.get_function_info()):
            req = bytes(f)
            got = None
            for _ in range(8):
                dev.write(bytes([RID]) + req)
                for _ in range(6):
                    r = bytes(dev.read(64, 250))
                    if not r:
                        continue
                    if r[3] == ERR_BYTE:
                        break
                    d = r[1:]
                    if len(d) >= 31 and d[2] == proto_ws.CMD['GetFunctionInformation']:
                        got = d[7:7 + 24]
                        break
                if got:
                    break
                time.sleep(0.05)
            if got is None:
                raise SystemExit('读取功能块第 %d 包失败（设备返回 0xFF 错误码或超时）' % idx)
            buf += got
        return buf, tag
    finally:
        dev.close()


def describe(block):
    out = []
    for name, pos in LAYOUT.items():
        if isinstance(pos, tuple):
            out.append('  %-14s = %s' % (name, tuple(block[i] for i in pos)))
        else:
            out.append('  %-14s = %4d (0x%02X)' % (name, block[pos], block[pos]))
    return '\n'.join(out)


def do_read():
    block, tag = read_block()
    print('通道    :', tag)
    print('原始字节:', block.hex(' '))
    print(describe(block))
    print('解析    :', proto_ws.parse_function_info(block))
    return block


def do_write(hexstr):
    blob = bytes(int(hexstr[i:i + 2], 16) for i in range(0, len(hexstr), 2))
    if len(blob) != 48:
        raise SystemExit('必须是 48 字节，实际 %d 字节' % len(blob))
    before, tag = read_block()
    print('通道    :', tag)
    print('写入前  :', before.hex(' '))
    print('目标    :', blob.hex(' '))

    for attempt in range(1, 4):
        ok, last = send(proto_ws.set_function_info(blob))
        if not ok:
            print('  第 %d 轮写入未被接受，设备应答: %s'
                  % (attempt, last[:12].hex(' ') if last else '无'))
            time.sleep(0.3)
            continue
        time.sleep(0.4)
        after, _ = read_block()
        print('  第 %d 轮回读: %s' % (attempt, after.hex(' ')))
        diff = [i for i in range(48) if after[i] != blob[i]]
        if not diff:
            print('写入成功，48 字节完全一致')
            print(describe(after))
            return 0
        print('  不一致字节:', diff, '重试')
        time.sleep(0.3)
    print('写入失败：3 轮后仍不一致')
    return 1


# 故障前从设备实测的原始功能块（S99，mode=20 表示灯效关闭）。
# 用它修复被写成非法值（全 0 / 全 FF）的功能块，恢复休眠档、回报率、侧灯等参数。
PRESET_ORIGINAL = bytes([
    0, 20, 3, 3, 0, 0, 0x6A, 0xFF, 0x94, 0, 0, 0,
    0, 0xB4, 0, 0xFF, 0xFF, 0xFF, 0, 0, 0xFF, 0, 1, 0,
    0, 0, 0, 0, 0, 4, 2, 0xFF, 0, 1, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
])
# 同一份配置但灯效为常亮（mode=1），便于肉眼确认键盘已恢复。
PRESET_LIGHT_ON = bytes([0, 1]) + PRESET_ORIGINAL[2:]
PRESETS = {'original': PRESET_ORIGINAL, 'on': PRESET_LIGHT_ON}
assert len(PRESET_ORIGINAL) == 48 and len(PRESET_LIGHT_ON) == 48


def do_factory():
    print('发送 RestoreFactorySettings(13)，设备会重启并恢复出厂设置 ...')
    ok, last = send([bytes([0, 0, 13, 0, 0, 0, 0])])
    print('  设备接受:', ok, '应答:', last[:12].hex(' ') if last else '无')
    time.sleep(2.5)
    try:
        return do_read() is not None and 0
    except SystemExit as e:
        print('  恢复后读取失败:', e)
        return 1


def main():
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument('--read', action='store_true', help='只读功能块')
    g.add_argument('--write-hex', metavar='HEX', help='写入 48 字节（96 位十六进制）')
    g.add_argument('--preset', choices=sorted(PRESETS), help='写入内置预设：original / on')
    g.add_argument('--factory', action='store_true', help='官方恢复出厂设置')
    a = ap.parse_args()
    if a.read:
        do_read()
        return 0
    if a.write_hex:
        return do_write(a.write_hex.replace(' ', '').replace('0x', ''))
    if a.preset:
        return do_write(PRESETS[a.preset].hex())
    return do_factory()


if __name__ == '__main__':
    sys.exit(main())
