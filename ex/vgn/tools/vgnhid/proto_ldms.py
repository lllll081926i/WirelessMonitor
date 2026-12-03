"""协议 E —— 鼠标（vgn-ldMs：Falcon3 / F1 V2 Extreme 等，reportId 160，32 字节）。

来源：class Wr。命令首字节=pr 功能码，第二字节=子命令。
电量：0x02/0x25 (GetDeviceInfo, 37) 响应 byte2 = 电量百分比（0..100）。
另有 0x50 主动上报帧：byte7 = 电量。
"""
REPORT_ID = 160
CMD = {
    'GetDeviceInfo': 2, 'SetDeviceInfo': 3, 'SetReportRate': 64, 'GetReportRate': 65,
    'SetSleepTime': 66, 'GetSleepTime': 67, 'SetDpiInfo': 68, 'GetDpiInfo': 69,
    'SetKeyIndex': 72, 'GetKeyInfo': 73, 'SetMacro': 74, 'GetMacro': 75,
    'SetLod': 76, 'GetLod': 77, 'SetDebounceTime': 78, 'GetDebounceTime': 79,
    'SetDeviceConfig': 101, 'GetDeviceConfig': 102, 'SetDongleLed': 178,
    'GetDongleLed': 179, 'SetRfPower': 180, 'GetRfPower': 181,
    'SetDpiCmd': 182, 'GetDpiCmd': 183, 'SetDpiDynSen': 184, 'GetDpiDynSen': 185,
}
SUB = {'version': 16, 'battery': 37, 'charging': 180}


def cmd(code, sub=0, size=32):
    f = bytearray(size)
    f[0] = code
    f[1] = sub
    return bytes(f)


def get_version():
    return cmd(CMD['GetDeviceInfo'], SUB['version'])


def get_battery():
    return cmd(CMD['GetDeviceInfo'], SUB['battery'])


def get_charging():
    return cmd(CMD['GetDeviceInfo'], SUB['charging'])


def get_model_id():
    return cmd(CMD['GetDeviceInfo'], 16)


def parse_input(t):
    d = bytes(t)
    code = d[0]
    out = {'code': code, 'raw': d.hex(' ')}
    if code == CMD['GetDeviceInfo']:
        if d[1] == SUB['battery']:
            out['battery'] = d[2]
        elif d[1] == SUB['version']:
            out['version'] = f'{d[9]}.{d[11]}'
    elif code == 0x50:
        out.update(battery=d[7], dpi_stage=d[10] - 1,
                   awake=not (d[1] == 0 and d[2] == 0))
    elif code == CMD['GetReportRate']:
        out['report_rate'] = d[1]
    return out
