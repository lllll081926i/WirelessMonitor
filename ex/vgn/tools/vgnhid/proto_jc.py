"""协议 F —— 鼠标（yongjiaxin，reportId 0x00，64 字节，0x55 帧头）。

来源：class od。帧格式：[0]=0x55 [1]=cmd [2..] 参数 ...，读到 reportId 0 的输入报告，
receivedData = data[8..64]，receivedData[0] 为回显 cmd。
电量：cmd 0x30 (GetBattery) -> receivedData[0]=电量, [1]=1 表示有线/无电池。
主动帧 0xFA/0xD0 -> [1]=电量。
"""
REPORT_ID = 0
CMD = {
    'QuickStart': 1, 'QuickEnd': 2, 'DeviceInfo': 3, 'GetVer': 4, 'GetFunc': 5,
    'SetFunc': 6, 'GetDefaultKeyMatrix': 7, 'GetUseKeyMatrix': 8,
    'SetUseKeyMatrix': 9, 'GetLedDefine': 10, 'SetLedDefine': 11, 'GetMacro': 12,
    'SetMacro': 13, 'GetPerformance': 14, 'SetPerformance': 15, 'SaveMacro': 16,
    'DeviceNotify': 31, 'SetLedMode': 33, 'SetDpiMode': 34, 'SetReportRate': 35,
    'GetBattery': 48, 'GetDeviceStatus': 49, 'EngerDonglePairMode': 229,
    'GetDonglePairStatus': 230, 'MouseOnline': 237, 'RestoreFactory': 238,
}


def frame(cmd, params=b'', size=64):
    f = bytearray([0x55, cmd]) + bytearray(params)
    f.extend(b'\x00' * max(0, size - len(f)))
    return bytes(f[:size])


def get_battery():
    return frame(CMD['GetBattery'])


def parse_input(data, report_id=0):
    d = bytes(data)
    if d and d[0] == report_id:
        d = d[1:]
    body = d[8:] if len(d) > 8 else d
    return {'cmd': d[1] if len(d) > 1 else None,
            'battery': body[0] if body else None,
            'wired': (body[1] == 1) if len(body) > 1 else None,
            'raw': d.hex(' ')}
