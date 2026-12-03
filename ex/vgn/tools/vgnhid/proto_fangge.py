"""协议 C —— 鼠标（fangge 方案，Dragonfly King / 早期 4K/8K 接收器方案）。

来源：class Zd（reportId=32，7 字节命令头 + 最大 63 字节输出报告）

帧结构 (sendCmd):
  [0]=0x11  [1]=0x00  [2]=len(cmd数组长度)  [3]=参数A[0]=1 [4]=参数A[1]=0
  [5]=参数B[0]=1  [6]=参数B[1]=0  [7..]=命令体  补 0 到 63 字节
命令体首字节 = Qd 命令码。

输入报告：去掉 reportId(32) 后 receivedData = data[7..]，receiveData[0] 为回显命令码。
"""
CMD = {
    'DeviceInfo': 1, 'GetUserConfig': 2, 'DongleDeviceInfo': 4,
    'GetUserMouseConfig': 8, 'SetUserMouseConfig': 136, 'GetUserDPI': 9,
    'SetUserDPI': 137, 'GetMacro': 65, 'SetMacro': 193,
    'SetMacroLoopType': 203, 'GetKeyMatrix': 64, 'SetKeyMatrix': 192,
    'DeviceReport': 240,
}

# GetUserMouseConfig 响应 41 字节内的字段（handleCfgData）
CFG_LAYOUT = {
    'wired_report_rate': 1, 'wireless_report_rate': 3, 'debounce': 7,
    'flags8': 8, 'battery': 9, 'sleep_time': 11, 'flags12': 12, 'lod': 13,
}


def frame(body, a=(1, 0), b=(1, 0), size=63):
    body = bytes(body)
    head = bytes([0x11, 0x00, len(body), a[0], a[1], b[0], b[1]])
    out = bytearray(head + body)
    out.extend(b'\x00' * max(0, size - len(out)))
    return bytes(out[:size])


def get_battery():
    """电池/整机状态都从 GetUserMouseConfig 的 byte9 里取。"""
    return frame(bytes([CMD['GetUserMouseConfig']]) + bytes(40))


def get_config():
    return frame(bytes([CMD['GetUserMouseConfig']]) + bytes(40))


def get_dpi():
    return frame(bytes([CMD['GetUserDPI']]) + bytes(56))


def set_config(blob41):
    assert len(blob41) == 41
    return frame(bytes([CMD['SetUserMouseConfig']]) + bytes(blob41))


def parse_config(payload):
    d = bytes(payload)
    return {
        'wired_report_rate': d[1], 'wireless_report_rate': d[3],
        'debounce': d[7], 'battery': d[9], 'sleep_time': d[11],
        'lod': d[13], 'is_wired': not (d[8] & 2),
        'motion_sync': bool(d[12] & 4), 'angle': bool(d[12] & 2), 'ripple': bool(d[12] & 1),
        'perf_state': 1 if d[12] & 8 else 0,
    }


def parse_input(data, report_id=32):
    d = bytes(data)
    if d and d[0] == report_id:
        d = d[1:]
    body = d[7:] if len(d) > 7 else d
    return {'cmd': body[0] if body else None, 'payload': body[1:], 'raw': d.hex(' ')}
