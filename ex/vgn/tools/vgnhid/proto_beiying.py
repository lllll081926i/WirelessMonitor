"""协议 I —— 键盘（beiying：V98Pro V3/V4、V87 V2、N75 V2、V108 系）。

来源：class io(reportId 9) / co(reportId 19)。这两种都是 0x55 头/或 7 字节头 + CRC。
电量：cmd 0x57(87) 0x21 = 0x82 系（GetPowerSupply / 0x30）——注意不同子型号：
  - io：sendCmd([0x87,0,0,1,0,2,0], 1) 读特征报告，byte8 = 电量
  - co：cmd 0x4A(74) 子 1 -> 响应 [4] = 电量
灯效：走 profile 页（co 用 profileBuf 偏移 33=模式, 6=方向, 83+2*mode=亮度…）
"""
IO_REPORT_ID = 9
CO_REPORT_ID = 19


def io_battery_frame():
    return bytes([0x87, 0x00, 0x00, 0x01, 0x00, 0x02, 0x00])


def io_version_frame():
    return bytes([0x82, 0x01, 0x00, 0x01, 0x00, 0x06, 0x00])


def crc_co(frame):
    """co.getCrc：reportId + sum(data) & 255，写入末字节。"""
    return (CO_REPORT_ID + sum(frame)) & 0xFF


def co_frame(body, total=19):
    f = bytearray(body)
    f.extend(b'\x00' * max(0, total - len(f)))
    f[-1] = crc_co(f[:-1])
    return bytes(f)


def co_battery_frame():
    return co_frame(bytes([0x4A, 0x01, 0x00, 0x00, 0x00]))

# ---------------------------------------------------------------- beiying 灯效
# 两套真正的实现：
#   io   (reportId 9, 无线 N75V2 / V87Pro 本体等, 520 字节 feature report)
#   co/so(reportId 19, 2.4G dongle 通道)
# 它们共用一个 512 字节的「配置页 profileBuf」，灯效字段固定在其中：
#   [6]      方向 1=反向
#   [9]      1=自定义逐键灯效
#   [10]     主灯模式
#   [24]     休眠档
#   [22]     tapDelay
#   [30]     lockWin
#   [33]     directionKey
#   [57+2*mode-1]  亮度（UI 0..5 -> 0..25，字节内再 *5）
#   [57+2*mode]    (speed<<4) | chromaFlag(7=幻彩,0=单色)
# 例：mode=1（常亮）亮度=3 速度=2 单色 -> [58]=15, [59]=(2<<4)|0=0x20

PROFILE_PAGE_SIZE = 512


def page_prefix(profile=0):
    """sendCmdProfile 的 7 字节前缀：4,0,0,1,0,128,0；随后接 512 字节 profile 页。"""
    return bytes([4, 0, 0, 1, 0, 128, 0])


def light_slot(mode, family='io'):
    """io 系（N75V2/V87Pro 等）槽位 57+2*mode；co/so 系（dongle 通道）是 83+2*mode。"""
    base = 83 if family == 'co' else 57
    return base + 2 * mode


def set_light_in_page(page, mode, luminance_ui, speed_ui, chroma, direction=False,
                      rgb=None, custom=False):
    """修改 512 字节配置页里的灯效字段（就地修改）。"""
    page = bytearray(page)
    page[6] = 1 if direction else 0
    page[9] = 1 if custom else 0
    page[10] = mode & 0xFF
    base = light_slot(mode)
    page[base - 1] = (5 * luminance_ui) & 0xFF
    page[base] = ((speed_ui & 0x0F) << 4) | (7 if chroma else 0)
    return bytes(page)


def parse_light_from_page(page):
    p = bytes(page)
    mode = p[10]
    base = light_slot(mode)
    return {
        'mode': mode,
        'custom': p[9] == 1,
        'direction': p[6] == 1,
        'luminance_ui': round(p[base - 1] / 5),
        'speed_ui': (p[base] >> 4) & 0x0F,
        'chroma': (p[base] & 0x0F) == 7,
    }


def profile_frame(page512, profile=0):
    """把 512 字节页写成 520 字节 feature report 内容（不含 reportId）。"""
    body = page_prefix(profile) + bytes(page512)
    return body[:520].ljust(520, b'\x00')


def custom_light_frame(rgb_list, start=0):
    """逐键灯效：SetLedDefine(cmd 11) 批量写 RGB 三元组，每包 56 字节（=18 键）。"""
    blob = bytearray()
    for r, g, b in rgb_list:
        blob += bytes([r & 0xFF, g & 0xFF, b & 0xFF])
    out = []
    for off in range(0, len(blob), 56):
        chunk = blob[off:off + 56]
        head = bytes([11, 0, (start + off) >> 8 & 0xFF, (start + off) & 0xFF, len(chunk), 0, 0])
        out.append(profile_frame(bytes(head) + bytes(chunk)))
    return out


def co_profile_packets(page512, chunk=14, area=0):
    """co（dongle 通道）的整页下发：每包 [4, total, seq, (area<<4)|len, ...data]。"""
    page512 = bytes(page512)
    total = (len(page512) + chunk - 1) // chunk
    out = []
    for seq in range(total):
        part = page512[seq * chunk:(seq + 1) * chunk]
        out.append(bytes([4, total & 0x7F, seq & 0x7F, (area << 4) | (len(part) & 0x0F)]) + part)
    return out
