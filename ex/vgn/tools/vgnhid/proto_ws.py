"""协议 J —— 键盘（weisheng：V98Pro / V98Pro V2 / S99 / S87 / VXE75 / N75 PRO / VXE V87）。

来源：class Wc（reportId 4）

帧结构（`createFullCommand`，7 字节头 + 数据）：
  [0] = 0
  [1] = 0
  [2] = cmd
  [3] = 本包数据长度
  [4] = 偏移低字节
  [5] = 偏移高字节
  [6] = 0
  [7..] = 数据
  然后：
    - 若 cmd ∈ {1 (QuickCommunicationStarts), 2 (QuickCommunicationEnd)} → 不补齐
    - direct（有线, dongle=0）：补 0 到 63 字节
    - dongle（2.4G）：补 0 到 31 字节
  注意：**这个家族没有 CRC**（`sendBuffer` 只回显比对前 3 字节）。

输入报告：`data[2]` = 回显 cmd，`payload = data[7..]`
  26 (GetBatterLevel)        → payload[0] = 电量
  5  (GetFunctionInformation)→ 24 字节功能块（两包拼 48）
  10 (GetCustomLightEffect)  → 逐键 RGB（每包 56）
  3  (GetVersion)            → payload[5]<<8|payload[4] 版本
"""
REPORT_ID = 4
LEN_WIRED = 63
LEN_DONGLE = 31

CMD = {
    'QuickCommunicationStarts': 1, 'QuickCommunicationEnd': 2, 'GetVersion': 3,
    'RestoreFactorySettings': 13, 'GetFunctionInformation': 5,
    'SetFunctionInformation': 6, 'GetLightEffectMatrix': 27,
    'GetCustomLightEffect': 10, 'SetCustomLightEffect': 11, 'ReadKey': 8,
    'FnReadKey': 38, 'ChangeKeys': 9, 'FnChangeKeys': 39,
    'GetBatterLevel': 26,
}

# 48 字节功能块字段（读回后 payload[0..47]）
FUNC_LAYOUT = {
    'mode': 1, 'luminance': 2, 'speed': 3, 'direction': 4, 'chroma': 5,
    'rgb': (6, 7, 8), 'color_index': 9, 'custom_rgb': (10, 11, 12),
    'dormancy': (13, 14), 'color_trigger': 18, 'direction_key': 19,
    'six_key': 20, 'lock_win': 21, 'report_rate': 22, 'impact_rate': 23,
    'impact_delay': 24, 'define_group': 25, 'side_mode': 26, 'os_mode': 27,
    'light_off': 28, 'side_luminance': 29, 'side_speed': 30,
    'side_chroma': 31, 'side_color': 32, 'scan_key_delay': 33, 'low_key_delay': 34,
}

MODES = {1: '常亮', 2: '呼吸', 3: '光谱循环', 4: '随波逐流', 5: '碧波荡漾',
         6: '繁星点点', 7: '川流不息', 8: '如影随行', 9: '重峦叠嶂', 10: '正弦波',
         11: '彩泉涌动', 12: '百花齐放', 13: '自定义', 14: '一石二鸟', 15: '峰回路转',
         16: '多彩纵横', 17: '漫天飞雪', 18: '流星赶月', 19: '自定义', 20: '关闭', 0: '关闭'}

DORMANCY = [[255, 255], [60, 0], [180, 0], [44, 1], [88, 2], [8, 7]]


def frame(cmd, data=b'', offset=0, dongle=False):
    """构造一帧。cmd ∈ {1,2} 时按客户端原样不补齐。"""
    d = bytes(data)
    head = bytes([0, 0, cmd & 0xFF, len(d) & 0xFF, offset & 0xFF, (offset >> 8) & 0xFF, 0])
    out = head + d
    if cmd in (CMD['QuickCommunicationStarts'], CMD['QuickCommunicationEnd']):
        return out
    size = LEN_DONGLE if dongle else LEN_WIRED
    return out.ljust(size, b'\x00')


def get_battery(dongle=False):
    """GetBatterLevel(26)：7 字节命令帧，响应 payload[0] = 电量。

    客户端原样就是 `new Uint8Array([0,0,hc.GetBatterLevel,6,0,0,0])`，不补齐。
    """
    return bytes([0, 0, CMD['GetBatterLevel'], 6, 0, 0, 0])


def get_function_info(dongle=False):
    """两包读 48 字节功能块（每包 24）。"""
    return [frame(CMD['GetFunctionInformation'], bytes(24), 0, dongle),
            frame(CMD['GetFunctionInformation'], bytes(24), 24, dongle)]


def set_function_info(blob48, dongle=False):
    """两包写 48 字节功能块。"""
    b = bytes(blob48)
    assert len(b) == 48, len(b)
    return [frame(CMD['SetFunctionInformation'], b[:24], 0, dongle),
            frame(CMD['SetFunctionInformation'], b[24:], 24, dongle)]


def set_light(blob48, mode=None, luminance=None, speed=None, chroma=None,
              rgb=None, off=False):
    """就地改 48 字节功能块里的灯效字段。

    off=True 写 `light_off = 1`（该字段是反逻辑：0=灯效开，非 0=关）。
    """
    b = bytearray(blob48)
    if mode is not None:
        b[FUNC_LAYOUT['mode']] = mode & 0xFF
    if luminance is not None:
        b[FUNC_LAYOUT['luminance']] = luminance & 0xFF
    if speed is not None:
        b[FUNC_LAYOUT['speed']] = {4: 0, 3: 1, 2: 2, 1: 3}.get(speed, speed) & 0xFF
    if chroma is not None:
        b[FUNC_LAYOUT['chroma']] = 1 if chroma else 0
    if rgb is not None:
        r, g, bb = rgb
        i = FUNC_LAYOUT['rgb'][0]
        b[i], b[i + 1], b[i + 2] = r & 0xFF, g & 0xFF, bb & 0xFF
    b[FUNC_LAYOUT['light_off']] = 1 if off else 0
    return bytes(b)


def parse_function_info(blob48):
    b = bytes(blob48)
    return {
        'mode': b[1], 'mode_name': MODES.get(b[1], '?'),
        'luminance': b[2],
        'speed_index': {0: 4, 1: 3, 2: 2, 3: 1}.get(b[3], b[3]),
        'direction': b[4] != 0,
        'chroma': b[5] != 0,
        'rgb': (b[6], b[7], b[8]),
        'light_on': b[28] == 0,
        'side_mode': b[26], 'side_luminance': b[29], 'side_speed': b[30],
        'side_chroma': b[31], 'side_color': b[32],
        'report_rate': b[22], 'os_mode': b[27] != 0, 'lock_win': b[21] != 0,
    }


def custom_light_frames(blob, dongle=False, chunk=56):
    """逐键灯效：按 56 字节分块（384 字节 = 6×56 + 48）。"""
    blob = bytes(blob)
    out = []
    off = 0
    while off < len(blob):
        part = blob[off:off + chunk]
        out.append(frame(CMD['SetCustomLightEffect'], part, off, dongle))
        off += chunk
    return out


def parse_battery(payload):
    d = bytes(payload)
    return {'level': d[0] if d else None}


def parse_input(data, report_id=REPORT_ID):
    """解析输入报告。data 可含或不含 reportId 字节（hidapi 含 / WebHID 不含）。"""
    d = bytes(data)
    if d and d[0] == report_id:
        d = d[1:]
    cmd = d[2] if len(d) > 2 else None
    payload = d[7:] if len(d) > 7 else b''
    out = {'cmd': cmd, 'payload': payload, 'raw': d.hex(' ')}
    if cmd == CMD['GetBatterLevel']:
        out['battery'] = payload[0] if payload else None
    return out
