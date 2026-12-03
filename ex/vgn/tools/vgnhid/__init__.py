#!/usr/bin/env python3
"""VGN 外设 HID 协议库（2.4G / 有线）。

快速开始
--------
>>> from vgnhid import transport, proto_ea
>>> devs = transport.list_devices()
>>> rec = devs[0]
>>> ch = transport.HidChannel(rec['path'], rec['vgn']['report_id'])
>>> ch.send_report(proto_ea.cmd_online(rec['vgn']['report_id']), rec['vgn']['report_id'])
>>> ch.send_report(proto_ea.cmd_battery(rec['vgn']['report_id']), rec['vgn']['report_id'])
>>> proto_ea.parse_input(ch.read(16, 200), rec['vgn']['report_id'])

模块
----
crc           : 四套校验算法
devices       : 161 条设备表 + customDeviceType -> 模块映射
transport     : hidapi 通道封装
proto_ea      : 鼠标 reportId 8（vgn-y2 / vgn-f1-pm）
proto_fangge  : 鼠标 reportId 32（vgn-king）
proto_kc2     : 鼠标 reportId 179/181（vgn-kc2）
proto_ldms    : 鼠标 reportId 160（vgn-ldMs）
proto_jc      : 鼠标 reportId 0 带 0x55 头（yongjiaxin）
proto_kb_ry   : 键盘 feature reportId 0（rongyuan / Neon75）
proto_beiying : 键盘 reportId 9 / 19（beiying）
proto_mn      : 键盘 reportId 0 带 0x55 头（arbit / FLASH68）
proto_td      : 键盘 reportId 240（yjxkeyboard / N87）
"""
__version__ = '1.0.0'
__all__ = [
    'crc', 'devices', 'transport',
    'proto_ea', 'proto_fangge', 'proto_kc2', 'proto_ldms', 'proto_jc',
    'proto_kb_ry', 'proto_beiying', 'proto_mn', 'proto_td', 'proto_ws',
]
from . import (  # noqa: F401,E402
    crc, devices, transport,
    proto_ea, proto_fangge, proto_kc2, proto_ldms, proto_jc,
    proto_kb_ry, proto_beiying, proto_mn, proto_td, proto_ws,
)
