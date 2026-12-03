"""用模拟器抓到的真实帧做回归：库生成的字节必须与厂商程序一致。"""
import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'code'))
import dareu950 as d

def h(s): return bytes.fromhex(s.replace(' ', ''))

# 全部来自 unicorn 模拟 OemDrv!0x449630 的实测输出
CASES = [
    ([],                        '08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 4D'),
    ([0x02, 0x01],              '08 02 01 00 00 00 00 00 00 00 00 00 00 00 00 00 4A'),
    ([0x04],                    '08 04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 49'),
    ([0x10, 0x01],              '08 10 01 00 00 00 00 00 00 00 00 00 00 00 00 00 3C'),
    ([0x07, 0x00, 0x10, 0x00, 0x01, 0xC7],
                                '08 07 00 10 00 01 C7 00 00 00 00 00 00 00 00 00 6E'),
    (list(range(1, 16)),        '08 01 02 03 04 05 06 07 08 09 0A 0B 0C 0D 0E 0F D5'),
    ([0xFF] * 15,               '08 FF FF FF FF FF FF FF FF FF FF FF FF FF FF FF 5C'),
]

def main():
    bad = 0
    for payload, want in CASES:
        got = d.build_frame(payload)
        ok = got == h(want)
        bad += not ok
        print(('PASS' if ok else 'FAIL'), 'payload=%-24s got=%s' % (payload, got.hex(' ')))
    # 校验和反向：解析回 payload
    for payload, want in CASES:
        body = d.parse_frame(h(want))
        ok = body is not None and body[:len(payload)] == bytes(payload)
        bad += not ok
        print(('PASS' if ok else 'FAIL'), 'parse', want.replace(' ', ''))
    # 电量帧
    print('battery frame', d.make_command(d.CMD_BATTERY).hex(' '))
    assert d.make_command(d.CMD_BATTERY) == h('08 04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 49')
    # LED 表：每 4 字节自带 0x55-R-G-B
    tbl = d.encode_led_table([(0xFF, 0, 0), (0, 0xFF, 0)])
    assert tbl == bytes([0xFF, 0, 0, 0x56, 0, 0xFF, 0, 0x56]), tbl.hex(' ')
    print('PASS led table', tbl.hex(' '))
    # DPI 表
    assert d.encode_dpi_table([400, 800]) == bytes([0x90, 0x01, 0x10, 0xB4, 0x20, 0x03, 0x30, 0x02])
    print('PASS dpi table', d.encode_dpi_table([400, 800]).hex(' '))
    print('\n失败项:', bad)
    return 1 if bad else 0

if __name__ == '__main__':
    sys.exit(main())
