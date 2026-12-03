"""协议 B —— 键盘（rongyuan 系，reportId=0，feature report，64 字节）。

来源：class uc（VGN Neon75 / Neon75 Air / Neon75 Turbo 等，customDeviceType='rongyuan'）

帧结构 (sendCmd):
  [0] 命令
  [1] profile / 子参数
  [2] 235/0xFF 等
  [3] 区块索引
  [4] 长度
  [5] 块内偏移
  [6] 0
  [7] = CRC = 255 - sum(frame[0..6]) & 255
  ... 补齐 0 到 64 字节（写块时 sendCmdWithBuffer 会紧跟 56B 数据）

灯效主区（SetMainLight = 7）8 字节布局:
  A[0]=7, A[1]=mode, A[2]=speed(0..4, 0=最快), A[3]=亮度 0..255,
  A[4]=色序/幻彩标志(7 或 8), A[5]=R, A[6]=G, A[7]=B
侧灯（SetSideLight = 8）同构。
"""
CMD = {
    'SetDeviceReset': 1, 'SetLowBatter': 2, 'SetReturnRate': 3, 'SetConfig': 4,
    'SetCloseLight': 5, 'SetKeyDebouncing': 6, 'SetMainLight': 7, 'SetSideLight': 8,
    'SetKeyOption': 9, 'SetKey': 10, 'SetMacro': 11, 'SetCustomizeLight': 12,
    'SetFnKey': 16, 'SetSleepTime': 17, 'SetSku': 80, 'SetMagneticAxisTravel': 101,
    'GetBatterLevel': 130, 'GetReturnRate': 131, 'GetConfig': 132, 'GetCloseLight': 133,
    'GetKeyDebouncing': 134, 'GetMainLight': 135, 'GetSideLight': 136,
    'GetKeyOption': 137, 'GetKey': 138, 'GetMacro': 139, 'GetCustomizeLight': 140,
    'GetDeviceInfo': 143, 'GetFnKey': 144, 'GetSleepTime': 145, 'GetSku': 208,
    'GetMagneticAxisTravel': 229, 'keyStaticCalibration': 28, 'keyDynamicCalibration': 30,
}

MAIN_MODES = {1: '常亮', 2: '呼吸', 3: '光谱循环', 4: '随波逐流', 5: '碧波荡漾',
              6: '繁星点点', 7: '川流不息', 8: '如影随行', 9: '重峦叠嶂', 10: '正弦波',
              11: '彩泉涌动', 12: '百花齐放', 13: '自定义', 14: '一石二鸟', 15: '峰回路转',
              16: '多彩纵横', 17: '漫天飞雪', 18: '流星赶月', 19: '踏雪无痕', 0: '关闭'}

SIDE_MODES = {1: '常亮', 3: '光谱循环', 4: '随波逐流', 0: '关闭'}


def checksum(frame):
    """class uc.getCrc: 255 - (sum & 255)，注意包含末尾的 0 占位。"""
    return (255 - (sum(frame) & 0xFF)) & 0xFF


def frame(cmd, params=(), pad=64):
    """通用帧：cmd + 参数字节 + CRC(+0 占位)，补齐到 pad。

    客户端实现是 `A = new Uint8Array(e.length+1); A.set(e); A[last]=crc(A)`，
    即 CRC 覆盖 cmd+params 以及末尾那个 0 占位（加 0 不影响求和）。
    """
    f = bytearray([cmd] + list(params))
    f.append(checksum(f))
    f.extend(b'\x00' * (pad - len(f)))
    return bytes(f)


def frame_with_payload(cmd, params, payload, pad=64):
    """sendCmdWithBuffer：cmd + 参数 + CRC + payload，补 0 到 pad。"""
    head = bytearray([cmd] + list(params))
    head.append(checksum(head))
    body = bytes(head) + bytes(payload)
    return body + b'\x00' * max(0, pad - len(body))


def get_battery(profile=0):
    return frame(CMD['GetBatterLevel'], (0, 0, 0, 0, 0, 0))


def get_main_light(profile=0):
    return frame(CMD['GetMainLight'], (0, 0, 0, 0, 0, 0))


def set_main_light(profile, mode, speed, luminance, chroma_flag, rgb):
    """8 字节主灯区：cmd, mode, speedByte, 亮度, 色序/幻彩, R, G, B。"""
    r, g, b = rgb
    return frame(CMD['SetMainLight'], (mode, speed, luminance, chroma_flag, r, g, b))


def set_side_light(profile, mode, speed, luminance, chroma_flag, rgb):
    r, g, b = rgb
    return frame(CMD['SetSideLight'], (mode, speed, luminance, chroma_flag, r, g, b))


def next_speed_byte(speed_index_1_to_4):
    """客户端把 UI 的 1..4 档映射为 3,2,1,0；4 档 = 0 最快。"""
    return {4: 0, 3: 1, 2: 2, 1: 3}.get(speed_index_1_to_4, 4)


def parse_main_light(buf):
    """响应 8 字节: [0]=cmd, [1]=mode, [2]=speedByte, [3]=亮度, [4]=色序, [5..7]=RGB"""
    d = bytes(buf)
    speed_ui = {4: 0, 3: 1, 2: 2, 1: 3}.get(d[2], 4)
    return {'mode': d[1], 'mode_name': MAIN_MODES.get(d[1], '?'),
            'speed_index': speed_ui, 'luminance': d[3],
            'chroma': (d[4] % 2 == 0 and d[4] != 4) or d[1] == 3,
            'rgb': (d[5], d[6], d[7])}


def parse_battery(buf):
    d = bytes(buf)
    return {'level': d[1] if len(d) > 1 else None}


def custom_light_chunks(cmd, profile, blob, pad=64):
    """自定义逐键灯效：把 blob 按 56 字节切块下发（GetCustomizeLight/SetCustomizeLight）。"""
    out = []
    total = len(blob)
    for i in range(0, total, 56):
        off = i
        n = min(56, total - i)
        params = (profile, 255, off // 56, n, 0, 0)
        out.append(frame_with_payload(cmd, params, blob[i:i + n], pad))
    return out


def get_custom_light(profile):
    """读回逐键灯效：7 个包（6*56 + 42）。"""
    out = []
    for i in range(6):
        out.append(frame(CMD['GetCustomizeLight'], (profile, 255, i, 56, 0, 0)))
    out.append(frame(CMD['GetCustomizeLight'], (profile, 255, 6, 42, 1, 0)))
    return out
