#!/usr/bin/env python3
"""协议库自检：不需要设备，验证所有帧构造与校验。"""
import sys

from vgnhid import (crc, devices, proto_ea, proto_fangge, proto_kc2, proto_ldms,
                    proto_jc, proto_kb_ry, proto_beiying, proto_mn, proto_td, proto_ws)

ok = fail = 0


def check(name, cond, detail=''):
    global ok, fail
    if cond:
        ok += 1
        print(f'  PASS  {name}')
    else:
        fail += 1
        print(f'  FAIL  {name}  {detail}')


print('== CRC 算法')
f = bytearray([8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0])
check('ea crc(85-sum)-rid', crc.crc_mouse_tail(f, 8) == (85 - sum(f)) % 256 - 8,
      crc.crc_mouse_tail(f, 8))
check('qmark', crc.crc_qmark([130, 0, 0, 0, 0, 0, 0, 0]) == (255 - 130) & 0xFF)
check('td', crc.crc_td(bytearray(63)[:]) == 0)
check('mn', crc.crc_mn(bytearray(64)) == 0)

print('== 设备表')
check('161 devices', len(devices.DEVICES) == 161, len(devices.DEVICES))
check('dispatcher king', devices.protocol_for(0x9981, 0x6002) == 'proto_fangge')
check('dispatcher y2', devices.protocol_for(0x3554, 0xFB3D) == 'proto_ea')
check('dispatcher n87', devices.protocol_for(0xA8A4, 0x2355) == 'proto_td')

print('== proto_ea')
b = proto_ea.cmd_set_light(2, 255, 0, 0, 2, 3, 8)
check('light frame len 16', len(b) == 16)
check('light crc', b[15] == (85 - (sum(b[:15]) & 0xFF) - 8) & 0xFF, b.hex())
check('read flash addr', proto_ea.cmd_read_flash(160, 7, 8)[2:5] == bytes([0, 0xA0, 7]))
light = proto_ea.light_frame_from_flash(bytes([0] * 160 + [2, 255, 0, 0, 2, 3, 0x4F, 1]))
check('flash light parse', light['mode'] == 2 and light['color'] == (255, 0, 0) and light['enabled'])

print('== proto_kb_ry')
fr = proto_kb_ry.set_main_light(0, 1, 3, 255, 7, (255, 0, 0))
check('kb frame', fr[:5] == bytes([7, 1, 3, 255, 7]) and fr[-1] == 0, fr[:9].hex())
check('kb crc', fr[8] == (255 - (sum(fr[:8]) & 0xFF)) & 0xFF, fr[:9].hex())
check('kb battery frame', proto_kb_ry.get_battery()[:2] == bytes([130, 0]))
check('kb custom 7 pkts', len(proto_kb_ry.get_custom_light(0)) == 7)

print('== proto_mn')
chk = proto_mn.build(proto_mn.CMD['GetFunc'], 0, bytes(56))
check('mn len 64', len(chk) == 64)
check('mn head 0x55', chk[0] == 0x55 and chk[1] == 5)
check('mn crc', chk[3] == sum(chk[4:64]) & 0xFF)

print('== proto_ws')
check('ws battery', proto_ws.get_battery() == bytes([0, 0, 0x1A, 6, 0, 0, 0]))
check('ws battery len 7', len(proto_ws.get_battery()) == 7)
check('ws func frame 63', len(proto_ws.get_function_info()[0]) == 63)

print('== proto_td')
check('td battery', proto_td.get_battery()[:4] == bytes([0x30, 2, 0, 2]))
check('td legacy crc', proto_td.legacy_frame(0x41, [1, 0, 0])[-1] ==
      (0xF0 + 0x41 + 1) & 0xFF)

print('== proto_beiying')
page = bytes(512)
p2 = proto_beiying.set_light_in_page(page, 1, 3, 2, False)
check('beiying parse', proto_beiying.parse_light_from_page(p2)['mode'] == 1)
check('beiying co battery', proto_beiying.co_battery_frame()[:2] == bytes([0x4A, 1]))
check('beiying page frame 520', len(proto_beiying.profile_frame(p2)) == 520)

print('== proto_fangge / kc2 / ldms / jc')
check('fangge head', proto_fangge.get_config()[:3] == bytes([0x11, 0, 0x29]))
check('kc2 cfg', proto_kc2.get_config()[0] == 6)
check('ldms battery', proto_ldms.get_battery()[:2] == bytes([2, 37]))
check('jc battery', proto_jc.get_battery()[:2] == bytes([0x55, 0x30]))

print(f'\n{ok} passed, {fail} failed')
sys.exit(1 if fail else 0)
