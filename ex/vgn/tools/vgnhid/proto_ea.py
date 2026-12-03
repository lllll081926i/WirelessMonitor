"""协议 A —— 鼠标主通道（报告 ID 8 或 32，16 字节定长帧）。

来源：web_index.js 中的 class da（vgn-y2 / vgn-f1-pm，reportId=8）
      以及 class Zd（vgn-king，reportId=32，Qd 命令族）。

帧结构（16 字节，写入 sendReport(reportId, frame[0..15])）：
  [0] 命令字
  [1] 0（固定）
  [2] 地址高字节   (ReadFlashData/WriteFlashData)
  [3] 地址低字节
  [4] 长度 / 参数
  [5..14] 数据
  [15] 校验 = (85 - sum(frame[0..14]) & 0xFF) - reportId   (mod 256)
  数据区固定 10 字节（索引 5..14）；getCrc 只累加 [0..len-2]，即不含最后一位。
"""
from .crc import crc_mouse_tail

REPORT_ID_DEFAULT = 8        # vgn-y2 / vgn-f1-pm
REPORT_ID_FANGGE_KING = 32   # vgn-king 走 proto_fangge，不用本模块

CMD = {
    'EncryptionData': 1, 'PCDriverStatus': 2, 'DeviceOnLine': 3, 'BatteryLevel': 4,
    'DongleEnterPair': 5, 'GetPairState': 6, 'WriteFlashData': 7, 'ReadFlashData': 8,
    'ClearSetting': 9, 'StatusChanged': 10, 'SetDeviceVidPid': 11,
    'SetDeviceDescriptorString': 12, 'EnterUsbUpdateMode': 13, 'GetCurrentConfig': 14,
    'SetCurrentConfig': 15, 'ReadCIDMID': 16, 'EnterMTKMode': 17, 'ReadVersionID': 18,
    'Set4KDongleRGB': 20, 'Get4KDongleRGBValue': 21, 'SetLongRangeMode': 22,
    'GetLongRangeMode': 23, 'SetDongleRGBBarMode': 24, 'GetDongleRGBBarMode': 25,
    'GetDongleVersion': 29, 'MusicColorful': 176, 'MusicSingleColor': 177,
    'WriteKBCIdMID': 240, 'ReadKBCIdMID': 241,
}

# Flash 偏移（ta 枚举）
FLASH = {
    'ReportRate': 0, 'maxDpiStage': 2, 'CurrentDPI': 4, 'LOD': 10, 'DPIValue': 12,
    'DPIColor': 44, 'DPIEffectMode': 76, 'DPIEffectBrightness': 78,
    'DPIEffectSpeed': 80, 'DPIEffectState': 82, 'Light': 160,
    'DebounceTime': 169, 'MotionSync': 171, 'SleepTime': 173, 'Angle': 175,
    'Ripple': 177, 'MovingOffLight': 179, 'PerformanceState': 181,
    'Performance': 183, 'SensorMode': 185, 'AngleTune': 189,
    'AngleTuneState': 191, 'SensorFPS20K': 225, 'WheelDebounceTime': 227,
    'DebounceReleaseTime': 229, 'KeyFunction': 96, 'ShortcutKey': 256,
    'Macro': 768, 'Sensor3955DPI': 6912,
}

# 灯效区 160..166 的字节布局（setMsLight 原样实现）
LIGHT_LAYOUT = ['mode', 'r', 'g', 'b', 'speed', 'brightness', 'crc']


def build(cmd, payload=b'', report_id=8, addr=None, length=None):
    f = bytearray(16)
    f[0] = cmd
    if addr is not None:
        f[2] = (addr >> 8) & 0xFF
        f[3] = addr & 0xFF
    if length is not None:
        f[4] = length
    for i, b in enumerate(payload[:10]):
        f[5 + i] = b
    f[15] = crc_mouse_tail(f[:15], report_id)
    return bytes(f)


def cmd_online(report_id=8):
    return build(CMD['DeviceOnLine'], report_id=report_id)


def cmd_battery(report_id=8):
    return build(CMD['BatteryLevel'], report_id=report_id)


def cmd_read_flash(addr, length=10, report_id=8):
    return build(CMD['ReadFlashData'], report_id=report_id, addr=addr, length=length)


def cmd_write_flash(addr, data, report_id=8):
    return build(CMD['WriteFlashData'], report_id=report_id, addr=addr,
                 length=len(data), payload=data)


def cmd_write_value(addr, value, report_id=8):
    """setDeviceEepromValue：写 2 字节 (value, 85-value)。"""
    return cmd_write_flash(addr, bytes([value & 0xFF, (85 - value) & 0xFF]), report_id)


def cmd_set_light(mode, r, g, b, speed, brightness, report_id=8):
    """setMsLight：整块写 160..166（7 字节，含自校验）。"""
    blk = bytearray([mode & 0xFF, r & 0xFF, g & 0xFF, b & 0xFF,
                     speed & 0xFF, brightness & 0xFF, 0])
    blk[6] = (85 - (sum(blk[:6]) & 0xFF)) & 0xFF
    return cmd_write_flash(FLASH['Light'], bytes(blk), report_id)


def cmd_dongle_rgb(mode, r, g, b, speed=8, brightness=9, report_id=8):
    """接收器 RGB 灯条 (SetDongleRGBBarMode = 24)。"""
    return build(CMD['SetDongleRGBBarMode'], bytes([mode, r, g, b, speed, brightness, 0]),
                 report_id=report_id)


def parse_input(data, report_id=8):
    """解析 16B 输入报告（receivedData = 去掉 report id 后的 16 字节）。"""
    d = bytes(data)
    if d and d[0] == report_id:
        d = d[1:]
    d = d[:16]
    cmd = d[0]
    res = {'cmd': cmd, 'raw': d.hex(' ')}
    if cmd == CMD['DeviceOnLine']:
        res.update(online=(d[5] == 1), addr=[d[8], d[7], d[6]])
    elif cmd == CMD['BatteryLevel']:
        res.update(level=d[5], charging=(d[6] == 1), voltage=(d[7] << 8) | d[8])
    elif cmd == CMD['ReadFlashData']:
        addr = (d[2] << 8) | d[3]
        n = d[4]
        res.update(addr=addr, length=n, data=d[5:5 + n])
    elif cmd == CMD['EncryptionData']:
        res.update(cid=d[9], mid=d[10], dev_type=d[11])
    elif cmd == CMD['GetDongleVersion']:
        res.update(dongle_version=f'{d[3]}.{d[4]}')
    return res


def light_frame_from_flash(flash, base=FLASH['Light']):
    """从 256 字节 Flash 镜像里解出灯效。"""
    mode = flash[base]
    return {
        'mode': mode,
        'color': (flash[base + 1], flash[base + 2], flash[base + 3]),
        'speed': min(flash[base + 4], 9),
        'brightness': min(flash[base + 5], 9),
        'enabled': flash[base + 7] == 1,
    }
