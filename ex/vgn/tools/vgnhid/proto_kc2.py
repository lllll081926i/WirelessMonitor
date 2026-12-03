"""协议 D —— 鼠标（vgn-kc2：Dragonfly 3/F1 V5 Turbo 等，reportId 179/181，32 字节）。

来源：class fr。command 首字节即功能码：
  0x04 = 版本, 0x06 = 整机配置/电量, 0x62 = 按键, 0x49 = DPI, 0x0A = 休眠时间,
  0x0E = 切 profile, 0x0F = 恢复出厂, 0x54 = 宏, 0x71 = 长包（>62B 数据分片）
电量：0x06 响应的 byte19 低 7 位（= 127 & t[19]）；
     0xE2(226) 响应 byte4 = 电量，byte5 = 当前 DPI 档，byte6 = 回报率。
"""
REPORT_CFG = 179
REPORT_SET = 181

CMD = {
    'version': 0x04, 'config': 0x06, 'key': 0x62, 'dpi': 0x49,
    'sleep': 0x0A, 'profile': 0x0E, 'restore': 0x0F, 'macro': 0x54,
    'long_data': 0x71, 'report_probe': 0x03,
}

CFG_OFFSETS = {
    'profile': 1, 'wired_report_rate_nibble': 2, 'wireless_report_rate_nibble': 3,
    'battery_7bit': 19, 'debounce': 30, 'fps20k': 52, 'mid': 57, 'lod': 61,
}


def cmd(code, size=32, **fields):
    f = bytearray(size)
    f[0] = code
    for k, v in fields.items():
        f[int(k)] = v
    return bytes(f)


def get_version():
    return cmd(CMD['version'], 63, **{'1': 1})


def get_config():
    return cmd(CMD['config'], 63)


def get_dpi():
    return cmd(CMD['dpi'], 63)


def set_profile(index):
    return cmd(CMD['profile'], 20, **{'1': index & 0xFF})


def restore():
    return cmd(CMD['restore'], 20, **{'1': 0xFF})


def parse_config(t):
    d = bytes(t)
    rate = ((d[2] if d[2] else d[3]) >> 4) & 0x0F
    return {
        'profile': d[1], 'report_rate_code': rate,
        'battery': 127 & d[19], 'debounce': d[30],
        'fps20k': 1 if d[52] == 1 else 0, 'mid': d[57], 'lod_raw': 3 & d[15],
        'ripple': bool(4 & d[15]), 'angle': bool(8 & d[15]),
        'motion_sync': bool(16 & d[15]), 'perf_state': bool(128 & d[15]),
    }


def parse_battery_report(t):
    d = bytes(t)
    return {'battery': d[4], 'dpi_stage': d[5], 'report_rate': d[6], 'awake': d[2] == 1}
