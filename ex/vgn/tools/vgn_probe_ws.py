"""S99 只读全量体检（仅发送 Get* 类命令，绝不发送 Set/Write 类命令）。

产出的每一项都可复现、可核对，用于写入 docs/15 的实测结论。
"""
import sys
import time

import hid

sys.path.insert(0, 'tools')
from vgnhid import proto_ws

RID = proto_ws.REPORT_ID
VID = 0x320F
PIDS = {0x5055: '有线本体', 0x5088: '2.4G 接收器'}
UP, USAGE = 0xFF1C, 146


def vendor_collections():
    out = []
    for d in hid.enumerate():
        if d['vendor_id'] == VID and d['usage_page'] == UP and d['usage'] == USAGE:
            out.append(d)
    return out


def open_dev(rec):
    dev = hid.device()
    dev.open_path(rec['path'])
    return dev


def ask(dev, payload, expect_cmd, tries=8, timeout=250):
    """发只读请求，返回 (去 reportId 后的字节串 or None, 原始帧 or b'')。"""
    req = bytes(payload)
    last = b''
    for _ in range(tries):
        dev.write(bytes([RID]) + req)
        for _ in range(6):
            r = bytes(dev.read(64, timeout))
            if not r:
                continue
            last = r
            if r[3] == 0xFF:
                break
            d = r[1:]
            if len(d) > 2 and d[2] == expect_cmd:
                return d, r
        time.sleep(0.05)
    return None, last


def section(title):
    print('\n' + '=' * 78)
    print(title)
    print('=' * 78)


def check_battery(rec, tag):
    section('1. 电量读取（只读）  %s  %04X:%04X' % (tag, rec['vendor_id'], rec['product_id']))
    dev = open_dev(rec)
    levels, raws = [], []
    try:
        for i in range(10):
            d, raw = ask(dev, proto_ws.get_battery(), proto_ws.CMD['GetBatterLevel'])
            if d is None:
                print('  第 %2d 次: 失败  原始=%s' % (i + 1, raw[:10].hex(' ')))
                continue
            raws.append(raw)
            levels.append(d[7])
            if i < 3:
                print('  第 %2d 次: 原始帧 = %s' % (i + 1, raw[:12].hex(' ')))
                print('           raw[7]=%d  raw[8]=%d  ← 电量在 raw[8]' % (raw[7], raw[8]))
                print('           去头后 d[7]=%d  payload 首字节=%d' % (d[7], d[7]))
        print('  10 次结果: %s' % levels)
        if not levels:
            print('  *** 全部失败。按两下键盘任意键（或插 USB-C）后重跑：')
            print('      2.4G 下键盘休眠时会统一回 04 00 00 FF…，这是正常休眠，不是故障。')
            print('      只有“按键后仍 0xFF” + “功能块全 00…00 FF…FF”才是配置被写坏。')
            return levels
        if levels:
            print('  一致: %s   范围合法(0..100): %s'
                  % (len(set(levels)) == 1, all(0 <= v <= 100 for v in levels)))
        # 间隔采样，观察是否变化（判断充电/放电趋势）；采样本身也会起到唤醒作用
        print('  间隔采样（每 5 秒一次，共 3 次）:')
        for _ in range(3):
            d, _ = ask(dev, proto_ws.get_battery(), proto_ws.CMD['GetBatterLevel'])
            print('    %s  ->  %s' % (time.strftime('%H:%M:%S'), d[7] if d else '失败'))
            time.sleep(5)
        # 电量字节位置反证：构造 16 字节视图，确认 raw[7] 恒为 0
        if raws:
            print('  反证与旧实现对比：旧代码读 raw[7] = %d（恒为 0）；正确位置 raw[8] = %d'
                  % (raws[0][7], raws[0][8]))
            print('  旧代码判据 raw[2]==0x1A = %s（raw[2]=0x%02X，恒不成立）'
                  % (raws[0][2] == 0x1A, raws[0][2]))
    finally:
        dev.close()
    return levels


def check_version(rec):
    section('2. 固件版本（只读，GetVersion=3，两包各 24B）')
    dev = open_dev(rec)
    try:
        for off in (0, 24):
            d, raw = ask(dev, bytes([0, 0, 3, 24, off, 0, 0]), 3)
            if d is None:
                print('  offset %-2d: 失败 %s' % (off, raw[:10].hex(' ')))
                continue
            print('  offset %-2d: %s' % (off, d[7:24].hex(' ')))
            if off == 0:
                # 客户端: i[5].toString(16) + i[4].toString(16).padStart(2,'0')
                print('           解析（客户端算法）: 主版本 %s.%s'
                      % (format(d[12], 'x'), format(d[11], 'x').rjust(2, '0')))
    finally:
        dev.close()


def check_func(rec):
    section('3. 48 字节功能块（只读，GetFunctionInformation=5，两包各 24B）')
    dev = open_dev(rec)
    try:
        block = b''
        for i, f in enumerate(proto_ws.get_function_info()):
            d, raw = ask(dev, f, proto_ws.CMD['GetFunctionInformation'])
            if d is None:
                print('  包 %d: 失败 %s' % (i, raw[:10].hex(' ')))
                return None
            block += d[7:7 + 24]
        print('  原始字节: %s' % block.hex(' '))
        print('  长度: %d' % len(block))
        print('  解析: %s' % proto_ws.parse_function_info(block))
        print('  灯效开关判定（客户端: [28]==0 = 开）: light_open=%s' % (block[28] == 0))
        print('  mode 值: %d' % block[1])
        return block
    finally:
        dev.close()


def check_custom_light(rec):
    section('4. 逐键灯效缓冲（只读，GetCustomLightEffect=10）')
    dev = open_dev(rec)
    try:
        total = b''
        for off in range(0, 384, 56):
            n = min(56, 384 - off)
            frame = bytes([0, 0, proto_ws.CMD['GetCustomLightEffect'], n,
                           off & 0xFF, (off >> 8) & 0xFF, 0])
            d, raw = ask(dev, frame, proto_ws.CMD['GetCustomLightEffect'])
            if d is None:
                print('  offset %-3d: 失败 %s' % (off, raw[:10].hex(' ')))
                break
            total += d[7:7 + n]
            print('  offset %-3d: 取 %d 字节, 回包前 12B = %s' % (off, n, d[7:19].hex(' ')))
        print('  累计: %d 字节' % len(total))
        if total:
            print('  非零字节数: %d / %d' % (sum(1 for b in total if b), len(total)))
    finally:
        dev.close()


def check_not_feature(rec):
    section('5. 反证：该集合不是 feature 通道（只读，不写）')
    dev = open_dev(rec)
    try:
        for rid in (RID, 0):
            try:
                r = dev.get_feature_report(rid, 64)
                print('  get_feature_report(%d) -> %s' % (rid, bytes(r[:10]).hex(' ')))
            except Exception as e:
                print('  get_feature_report(%d) -> 抛错: %s: %s' % (rid, type(e).__name__, e))
        print('  结论: 官方客户端用 sendReport（Output Report），不是 sendFeatureReport')
    finally:
        dev.close()


def check_collections():
    section('6. 同一设备的 collection 混乱（只读枚举）')
    allc = [d for d in hid.enumerate() if d['vendor_id'] == VID]
    print('  0x%04X 共 %d 个 HID collection/接口：' % (VID, len(allc)))
    for d in allc:
        mark = '  ← 厂商自定义集合（协议命令走这里）' if d['usage_page'] == UP and d['usage'] == USAGE else ''
        print('    pid=%04X up=0x%04X u=%-4d if=%-2s %-22s%s'
              % (d['product_id'], d['usage_page'], d['usage'],
                 d.get('interface_number'), d.get('product_string'), mark))
    print('  只按 VID/PID 匹配会命中 %d 个；实测其中非 0xFF1C 集合发命令无响应或 read 抛 OSError'
          % len(allc))


def main():
    recs = vendor_collections()
    if not recs:
        print('未找到 0x%04X 的厂商集合（up=0x%04X u=%d）' % (VID, UP, USAGE))
        return 1
    check_collections()
    for rec in recs:
        tag = PIDS.get(rec['product_id'], '未知')
        check_battery(rec, tag)
        check_version(rec)
        check_func(rec)
        check_custom_light(rec)
        check_not_feature(rec)
    return 0


if __name__ == '__main__':
    sys.exit(main())
