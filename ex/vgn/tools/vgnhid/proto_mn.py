"""协议 H —— 键盘（arbit：FLASH68 / FLASH68+，reportId 0，64 字节，0x55 帧头）。

来源：class mn。帧结构：
  [0]=0x55  [1]=cmd  [2]=0  [3]=sum(frame[4:64])&255  [4]=数据长度
  [5..6]=地址(小端)  [7]=0  [8..]=数据（≤56）
配置区按 profile 分页，每页 64 字节（funcBuf），灯效在 funcBuf 内固定偏移：
  主灯  [8]=mode [9]=亮度(0..100, UI*25) [10]=4-speed [11]=方向
        [12]=幻彩 [13]=预设色号 [14..16]=RGB
  侧灯  [24]=mode [25]=亮度 [26]=4-speed [27]=幻彩 [28]=色号 [29..31]=RGB
  电量  [32]&0x7F=电量  [37]: 0x0F=有线, 非 0=充电中
"""
REPORT_ID = 0
CMD = {
    'Start': 1, 'End': 2, 'GetInfo': 3, 'GetBase': 4, 'GetFunc': 5, 'SetFunc': 6,
    'GetDefaultKeyMatrix': 7, 'GetUseKeyMatrix': 8, 'SetUseKeyMatrix': 9,
    'GetLedDefine': 10, 'SetLedDefine': 11, 'GetMacro': 12, 'SetMacro': 13,
    'SetProfile': 14, 'GetDongleDevLink': 15, 'SyncLightDownload': 221,
    'SyncLightUpload': 222, 'FactoryReset': 238,
    'GetKeyTriggerTravel': 160, 'SetKeyTriggerTravel': 161, 'GetDksInfo': 162,
    'SetDksInfo': 163, 'GetMtKeyInfo': 164, 'SetMtKeyInfo': 165,
    'GetTglKeyInfo': 166, 'SetTglKeyInfo': 167, 'StartCalibration': 168,
    'EndCalibration': 169, 'GetCalibrationInfo': 170, 'GetAppDefine': 241,
    'SetAppDefine': 242,
}

FUNC_LAYOUT = {
    'report_rate': ('byte', 4, 0x0F), 'tick': ('byte', 4, 0x70, 4),
    'lock_win': ('bit', 6, 0x01), 'lock_alt_tab': ('bit', 6, 0x02),
    'lock_alt_f4': ('bit', 6, 0x04), 'key_shake': ('byte', 7, 0xE0, 5),
    'main_mode': ('byte', 8), 'main_luminance': ('lvl25', 9),
    'main_speed': ('inv4', 10), 'main_direction': ('bool', 11),
    'main_chroma': ('bool', 12), 'main_color_index': ('byte', 13),
    'main_rgb': ('rgb', 14), 'side_mode': ('byte', 24),
    'side_luminance': ('lvl25', 25), 'side_speed': ('inv4', 26),
    'side_chroma': ('bool', 27), 'side_color_index': ('byte', 28),
    'side_rgb': ('rgb', 29), 'battery': ('byte', 32, 0x7F),
    'sleep_time': ('byte', 35), 'power_flags': ('byte', 37),
}


def checksum(f):
    return sum(bytes(f)[4:64]) & 0xFF


def build(cmd, addr=0, data=b'', size=64):
    f = bytearray(size)
    f[0] = 0x55
    f[1] = cmd
    f[2] = 0
    f[4] = len(data)
    f[5] = addr & 0xFF
    f[6] = (addr >> 8) & 0xFF
    f[8:8 + len(data)] = data
    f[3] = checksum(f)
    return bytes(f)


def get_func(profile):
    """读 64 字节功能/灯效区：两次读（addr=profile*64+0 长度 56，再 +56 长度 8）。"""
    base = profile * 64
    return [build(CMD['GetFunc'], base, bytes(56)),
            build(CMD['GetFunc'], base + 56, bytes(8))]


def set_func(profile, funcbuf64):
    base = profile * 64
    return [build(CMD['SetFunc'], base, bytes(funcbuf64[:56])),
            build(CMD['SetFunc'], base + 56, bytes(funcbuf64[56:64]))]


def get_battery_hint(profile=0):
    return get_func(profile)


def parse_func(funcbuf):
    f = bytes(funcbuf)
    return {
        'report_rate': f[4] & 0x0F,
        'main': {'mode': f[8], 'luminance': round(f[9] / 25),
                 'speed_index': 4 - f[10], 'direction': f[11] == 1,
                 'chroma': f[12] == 1, 'color_index': f[13],
                 'rgb': (f[14], f[15], f[16])},
        'side': {'mode': f[24], 'luminance': round(f[25] / 25),
                 'speed_index': 4 - f[26], 'chroma': f[27] == 1,
                 'color_index': f[28], 'rgb': (f[29], f[30], f[31])},
        'battery': f[32] & 0x7F,
        'wired': f[37] == 0x0F,
        'charging': f[37] != 0 and f[37] != 0x0F,
    }
