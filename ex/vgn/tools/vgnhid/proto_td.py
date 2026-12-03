"""协议 G —— 键盘（yjxkeyboard，VGN N87，reportId 240，63 字节）。

来源：class Td。帧结构：
  [0]=cmd  [1]=0x02  [2]=校验(仅数据包)  [3]=数据长度  [4..5]=地址 16bit
  [6]=子索引  [7..]=数据（≤56）
校验（两套，别混）：
  1) 协议帧 calculateProtocolChecksum = sum(frame[3:]) & 0xFF，写入 frame[2]（仅当有数据时）
  2) 老式 sendCmd：crc = (reportId + sum(frame)) & 0xFF，写入**最后一字节**
电量：cmd 0x30(48) 用协议帧，数据区前两字节 = [电量, 是否充电]。
背光：cmd 0x13(19) 读 10 字节；cmd 0x14(20) 写 10 字节（同样用协议帧）。
其它：0x03 版本(56B)，0x08 键矩阵，0x18/0x19 图层等。
"""
REPORT_ID = 240
MAX_DATA = 56
CMD = {
    'QuickStart': 1, 'QuickEnd': 2, 'DeviceInfo': 3, 'GetVersion': 3,
    'GetFunc': 5, 'SetFunc': 6, 'GetKeyMatrix': 8, 'SetKeyMatrix': 9,
    'GetLedDefine': 10, 'SetLedDefine': 11, 'GetMacro': 12, 'SetMacro': 13,
    'GetBattery': 48, 'GetBacklight': 19, 'SetBacklight': 20,
    'FactoryReset': 204,
}

# Id 颜色表（背光 byte7 -> 颜色）
COLORS = ['#FF0000', '#FF7200', '#FFF005', '#00D70F', '#00FFFF',
          '#0000FF', '#800080', '#FFFFFF']


def checksum(f):
    return sum(bytes(f)[3:]) & 0xFF


def build(cmd, length=0, addr=0, sub=0, data=b'', with_checksum=False):
    f = bytearray(63)
    f[0] = cmd & 0xFF
    f[1] = 0x02
    f[3] = length & 0xFF
    f[4] = addr & 0xFF
    f[5] = (addr >> 8) & 0xFF
    f[6] = sub & 0xFF
    f[7:7 + len(data)] = data
    if with_checksum:
        f[2] = checksum(f)
    return bytes(f)


def get_battery():
    return build(CMD['GetBattery'], 2)


def get_backlight():
    return build(CMD['GetBacklight'], 10)


def set_backlight(blob10, with_checksum=True):
    assert len(blob10) == 10
    return build(CMD['SetBacklight'], 10, data=blob10, with_checksum=with_checksum)


def legacy_frame(cmd, params=b'', min_len=19):
    """老式 sendCmd：[cmd, params...] 补 0 到 >=19，最后一字节 = (reportId + sum) & 0xFF。"""
    f = bytearray([cmd]) + bytearray(params)
    f.extend(b'\x00' * max(1, min_len - len(f)))
    f[-1] = (REPORT_ID + sum(f[:-1])) & 0xFF
    return bytes(f)


def parse_battery(payload):
    d = bytes(payload)
    return {'level': d[0], 'charging': d[1] == 1}


def parse_backlight(payload):
    d = bytes(payload)
    if len(d) < 8:
        return {'error': 'short'}
    return {
        'open': d[0] == 1,
        'mode': d[2] if d[0] == 1 else -1,
        'brightness_level': d[3], 'brightness': 4 - d[3] if d[3] <= 4 else None,
        'speed_level': d[4], 'speed': 4 - d[4] if d[4] <= 4 else None,
        'color_index': d[7],
        'color': COLORS[d[7]] if d[7] < len(COLORS) else None,
        'chroma': d[7] == len(COLORS),
    }
