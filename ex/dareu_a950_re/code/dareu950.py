#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
达尔优 A950 无线鼠标（Dareu A950, VID 0x260D）协议库
=====================================================

格式来源分两类，文件中逐处标注：
  [模拟]  对官方设置程序 `OemDrv.exe` 的静态逆向 + unicorn 指令级模拟
  [真机]  在本机 A950（2.4G 接收器）上只读实测，见 evidence/readonly-probe.log

下行与上行是**两个不同的 HID 集合**（2024 版官方程序也是这样找的，
`HidP_GetCaps` 判 InputReportByteLength == 0x11）：

    [真机] 命令  → usage_page 0xFF02, 17 字节 Feature Report, report id 0x08
    [真机] 应答  → usage_page 0xFF01, 17 字节 Input   Report, report id 0x09

两者都是 `chk = (0x55 - sum(frame[:16])) & 0xFF`。

本库默认**只读**：写 EEPROM 的方法在 `allow_write=False` 时直接抛
`PermissionError`，不会碰鼠标的持久配置。

依赖：pip install hidapi    （纯 Python 侧只用 hid 包，不做任何驱动安装）
"""

from __future__ import annotations

import time
from dataclasses import dataclass, field
from typing import Iterable, List, Optional, Sequence, Tuple

try:                       # 允许在无硬件的机器上 import 做单测
    import hid             # type: ignore
except Exception:          # pragma: no cover
    hid = None


# ----------------------------------------------------------------------------
# 常量
# ----------------------------------------------------------------------------

VENDOR_ID = 0x260D

#: [真机] 本机枚举到 2.4G 接收器为 0x1074（product_string = "2.4G Wireless Receiver"）
PID_24G = 0x1074
#: Cfg.ini 里 PID=0x1084 / PID2=0x1074，两个都在尝试列表里
PID_ALT = 0x1084

#: 本库优先尝试的 PID 顺序（命中哪个用哪个）
PID_ORDER = (PID_24G, PID_ALT)

#: 下行命令通道 [真机]
USAGE_PAGE_CMD = 0xFF02
CMD_USAGE = 2
#: 上行应答通道 [真机]
USAGE_PAGE_RESP = 0xFF01
RESP_USAGE = 0

REPORT_ID = 0x08         # 下行 feature report id  [模拟+真机]
REPORT_LEN = 17          # 1 字节 report id + 15 字节 payload + 1 字节校验
PAYLOAD_LEN = 15

RESP_REPORT_ID = 0x09    # 上行 input report id    [真机]
RESP_LEN = 17

#: 校验基准常数（0x449630 里 `mov al,0x55`）[模拟]；上行帧同式 [真机]
CHECK_BASE = 0x55

# --- 命令字（0x447BE0 GetData / 0x4485A0 SendCMD 的调用点立即数） ------------
CMD_NONE = 0x00
CMD_TELL_STATUS = 0x01   # TellDrvStatus
CMD_MODE = 0x02          # 切换/生效通知
CMD_CONNECT = 0x03       # 连接状态
CMD_BATTERY = 0x04       # 电量 + 充电状态  ← 关键
CMD_EEPROM_WRITE = 0x07  # EEPROM 写（灯光/DPI/按键全部走这里）
CMD_EEPROM_READ = 0x08   # EEPROM 读
CMD_PROFILE = 0x0E       # 当前配置档
CMD_FLAG = 0x0F          # 查询某布尔标志
CMD_HANDSHAKE = 0x10     # 握手/固件版本

# --- EEPROM 内的配置表位置（0x448F20 / 0x449280 / 0x449040 的立即数） --------
EE_LED_RGB16 = 0x60      # 官方 0x449280 传给 sub_448a50 的首参（十进制 96）；
                         # [真机] 该地址实际是 12 条 4 字节按键/宏映射记录（KM=12），
                         # 不是 RGB 色表 —— 禁止往这里写 RGB，见 docs/unknowns.md
EE_LED_RGB8 = 0x2C       # 8 分区 RGB 表：0x2C..0x4B，32 字节，8 组×4，真机全部校验通过
EE_DPI_TABLE = 0x0C      # [真机] 否定：0x0C 起不是 DPI 表，地址仍未知（未知项 4）
EE_LED_MODE = 0x02       # 兼容保留：旧版把模式写在 0x02
EE_LED_MODE_BLOCK = 0xA0  # 灯效主控 7 字节块
EE_LED_BRIGHT = 0x04     # 亮度档位（实测存的是 UI 档位 0..10，不是 0..255）
EE_LED_SPEED = 0x0A      # 灯效速度档位
EE_LED_ONOFF = 0xAF      # 灯光总开关（语义待确认，见 docs/unknowns.md）
EE_LED_DPI_LED = 0xB1    # DPI 指示灯
EE_LED_DPI_COLOR = 0xA9  # DPI 灯颜色
EE_SLEEP_EFF = 0xAD      # 静止节能时间（值 = 秒/10）
EE_LED_LOGO = 0xB3       # LOGO 灯效
EE_DEBOUNCE = 0x46       # 按键去抖
EE_LED_BREATH = 0xA0
EE_EXTRA_A = 0x4C
EE_EXTRA_B = 0x58
EE_EXTRA_C = 0x54
EE_POWER_SIDE = 0x50

#: 模式编码映射（UI → 线上，0x40FF0F~0x40FFC7 的分支表）
MODE_MAP = {0: 0, 1: 2, 2: 1, 3: 0, 4: 3, 5: 5, 6: 7, 7: 7}

#: 线上字节 → UI 模式的反向推断。线上 7 有两义，靠辅色是否清零区分
ONLINE_TO_UI = {0: 3, 1: 2, 2: 1, 3: 4, 5: 5, 7: 6}

#: UI 模式名（Cfg/text.xml 的 tc_led_mode1..7）
MODE_NAMES = {0: '未定义', 1: '常亮', 2: '呼吸', 3: '流光', 4: '霓虹',
              5: '跑马', 6: '混彩呼吸', 7: '关闭'}

#: 哪些模式用 PAL_DIM/PAL_ALT2（仅模式 3 走这条）
DIM_PALETTE_MODES = {3}
#: 完全不查调色板的模式
NO_PALETTE_MODES = {0, 7}

#: 调色板（PE .data，紧跟 0x5D4593 / 0x5D459F / 0x5D4587 / 0x5D457B）
PAL_MAIN = [0, 255, 230, 210, 190, 170, 150, 130, 110, 70, 40, 0]
PAL_ALT  = [0, 45, 50, 75, 100, 125, 150, 175, 200, 225, 255, 0]
PAL_DIM  = [0, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0]
PAL_ALT2 = [0, 72, 92, 112, 132, 152, 172, 192, 212, 232, 252, 0]

#: 亮度档位（0x5D456F）
BRIGHT_STEPS = [0, 16, 30, 60, 90, 128, 150, 180, 210, 230, 255, 0]

#: EEPROM 单包最多携带的字节数（0x448AD9 里 `mov ebx,0xA`）[模拟]
#: [真机] len=10 成功，len=11 起应答 status=1 —— 与 10 一致
DEFAULT_CHUNK = 10

#: 一次 EEPROM 读的长度上限 [真机]
MAX_READ_CHUNK = 10


# ----------------------------------------------------------------------------
# 帧编解码
# ----------------------------------------------------------------------------

def checksum(payload: bytes) -> int:
    """17 字节帧的末字节：chk = (0x55 - sum(frame[:16])) & 0xFF。

    [模拟] OemDrv 0x449630 求和 16 字节后 `0x55 - sum`。
    [真机] 下行 payload=[] → 4D；上行 `09 04 00 …` → E2，同式成立。
    """
    return (CHECK_BASE - sum(payload)) & 0xFF


def build_frame(payload: Sequence[int]) -> bytes:
    """把 15 字节以内的 payload 打成 17 字节下行 HID feature report。"""
    body = bytes(payload)[:PAYLOAD_LEN]
    body = body + bytes(PAYLOAD_LEN - len(body))
    frame = bytes([REPORT_ID]) + body
    return frame + bytes([checksum(frame)])


def parse_frame(frame: bytes, expect_id: Optional[int] = REPORT_ID) -> Optional[bytes]:
    """校验并返回去掉 report id 的 15 字节 body；校验错/ID 不符返回 None。

    expect_id=None 表示不检查 report id（上行 0x09 与下行 0x08 都能用）。
    """
    if len(frame) < REPORT_LEN:
        return None
    frame = bytes(frame[:REPORT_LEN])
    if expect_id is not None and frame[0] != expect_id:
        return None
    if checksum(frame[:16]) != frame[16]:
        return None
    return frame[1:16]


def parse_response(frame: bytes) -> Optional[bytes]:
    """解析上行 input report（report id 0x09），返回 15 字节 body。

    [真机] Windows 上 hidapi 的 read() 会带回 report id，所以先按 0x09 解析；
    个别平台会剥掉 report id，此时按 0x08 之外的任意 id 兜底校验一次。
    """
    if not frame:
        return None
    raw = bytes(frame)
    if len(raw) >= RESP_LEN and raw[0] == RESP_REPORT_ID:
        return parse_frame(raw[:RESP_LEN], RESP_REPORT_ID)
    # 兜底：某些平台不带 report id（15 字节 body + 1 字节校验）
    if len(raw) >= 16 and checksum(raw[:15]) == raw[15] and raw[0] not in (REPORT_ID,):
        return raw[:15]
    return None


def make_command(cmd: int, data: bytes = b"") -> bytes:
    """通用命令帧：payload = cmd + data。"""
    return build_frame(bytes([cmd]) + bytes(data))


def make_handshake() -> bytes:
    """握手帧。payload = `10 00 00 00 01`（0x448970 的调用点立即数）[模拟]。"""
    return build_frame(bytes([CMD_HANDSHAKE, 0x00, 0x00, 0x00, 0x01]))


def make_eeprom_write(addr: int, data: bytes, chunk: int = DEFAULT_CHUNK) -> bytes:
    """EEPROM 写帧（0x07）。

    布局（unicorn 模拟 0x448A50 的输出，见 evidence/verify.log）：
        08 07 00 <addrHi> <addrLo> <len> <data…> <chk>

    长写会被切成 chunk（默认 10）字节一包，地址逐包递增：
        addr=0x2C len=0x14 chunk=10
        → 08 07 00 00 2C 0A 11..1A 39
        → 08 07 00 00 36 0A 1B..24 CB
    """
    chunk = chunk or DEFAULT_CHUNK
    blob = bytes(data)
    if not blob:
        body = bytes([CMD_EEPROM_WRITE, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, 0])
        return build_frame(body)
    out = bytearray()
    off = 0
    while off < len(blob):
        piece = blob[off:off + chunk]
        cur = (addr + off) & 0xFFFF
        body = bytes([CMD_EEPROM_WRITE, 0x00, (cur >> 8) & 0xFF, cur & 0xFF,
                      len(piece)]) + piece
        out += build_frame(body)
        off += len(piece)
    return bytes(out)


def make_eeprom_read(addr: int, length: int, chunk: int = MAX_READ_CHUNK) -> bytes:
    """EEPROM 读帧（0x08）：`08 08 00 <addrHi> <addrLo> <len>`，无数据段。

    [真机] 帧头确认为此格式；单包 len 上限 10（11 起应答 status=1）。
    """
    chunk = min(chunk or MAX_READ_CHUNK, MAX_READ_CHUNK)
    out = bytearray()
    off = 0
    while off < length:
        piece = min(chunk, length - off)
        cur = (addr + off) & 0xFFFF
        body = bytes([CMD_EEPROM_READ, 0x00, (cur >> 8) & 0xFF, cur & 0xFF, piece])
        out += build_frame(body)
        off += piece
    return bytes(out)


# ----------------------------------------------------------------------------
# 灯光表编码（0x448F20 / 0x449280）
# ----------------------------------------------------------------------------

def encode_led_table(colors: Iterable[Sequence[int]]) -> bytes:
    """把 [(R,G,B), …] 编成设备用的 4 字节一组：R, G, B, 0x55-R-G-B。

    [模拟] 0x448F20：每组第 4 字节 = 0x55 - R - G - B。
    [真机] EE 0x2C 读回 `ff 00 00 56 | 00 00 ff 56 | 00 ff 00 56 | ff ff 00 57`，
          校验位与编码一致。
    """
    out = bytearray()
    for c in colors:
        r, g, b = (int(c[0]) & 0xFF, int(c[1]) & 0xFF, int(c[2]) & 0xFF)
        out += bytes([r, g, b, (CHECK_BASE - r - g - b) & 0xFF])
    return bytes(out)


def decode_led_table(blob: bytes) -> List[Tuple[int, int, int]]:
    """encode_led_table 的逆：4 字节一组解回 [(R,G,B)…]，校验错的组返回 (-1,-1,-1)。"""
    out = []
    for i in range(0, len(blob) - 3, 4):
        r, g, b, c = blob[i:i + 4]
        out.append((r, g, b) if (CHECK_BASE - r - g - b) & 0xFF == c else (-1, -1, -1))
    return out


def encode_led_mode_packet(mode: int, bright: int, speed: int,
                           rgb: Sequence[int] = (255, 0, 0),
                           color_index: int = 0, color2_index: int = 0) -> bytes:
    """灯光主控参数包：EE 0xA0 起 7 字节 + 亮度 EE 0x04 + 速度 EE 0x0A。

    [模拟] OemDrv 0x40FEE6~0x4100D0 逐字节拼出：
        buf[0] = 模式（经过 MODE_MAP 映射）
        buf[1..3] = R,G,B
        buf[4] = 辅色 1（PAL_MAIN[ci] / PAL_DIM[ci]）
        buf[5] = 辅色 2（PAL_ALT[c2] / PAL_ALT2[c2]）
        buf[6] = 0x55 - 前 6 字节之和
    [真机] EE 0xA0 读回 `03 ff 00 ff 96 96 28`，尾字节 0x28 与上式一致。
    """
    mapped = MODE_MAP.get(mode & 0xFF, mode & 0xFF)
    r, g, b = (int(rgb[0]) & 0xFF, int(rgb[1]) & 0xFF, int(rgb[2]) & 0xFF)
    if mode in NO_PALETTE_MODES:
        c1 = c2 = 0
    elif mode in DIM_PALETTE_MODES:
        c1 = PAL_DIM[color_index % len(PAL_DIM)]
        c2 = PAL_ALT2[color2_index % len(PAL_ALT2)]
    else:
        c1 = PAL_MAIN[color_index % len(PAL_MAIN)]
        c2 = PAL_ALT[color2_index % len(PAL_ALT)]
    body = bytes([mapped, r, g, b, c1, c2])
    body += bytes([(CHECK_BASE - sum(body)) & 0xFF])
    frames = make_eeprom_write(EE_LED_MODE_BLOCK, body)
    if (mode & 0xFF) != 0:    # 模式 0 在厂商代码里被 0x40FFC7 改写成读回值，不单独下发
        frames += make_eeprom_write(EE_LED_BRIGHT, bytes([bright & 0xFF]))
        frames += make_eeprom_write(EE_LED_SPEED, bytes([speed & 0xFF]))
    return frames


def decode_led_mode_block(blob: bytes) -> Optional[dict]:
    """解 EE 0xA0 的 7 字节主控块，返回模式/颜色/辅色/校验结果。

    [真机] `03 ff 00 ff 96 96 28` → 线上 3（UI 4 霓虹）、RGB(255,0,255)、
    辅色 150/150、校验 OK。
    """
    if len(blob) < 7:
        return None
    mode, r, g, b, c1, c2, chk = blob[:7]
    online = mode
    ui = ONLINE_TO_UI.get(online, 0)
    if online == 7 and c1 == 0 and c2 == 0:
        ui = 7                       # 线上 7 + 辅色清零 = 关闭
    return {
        'online_mode': online,
        'ui_mode': ui,
        'mode_name': MODE_NAMES.get(ui, '未知'),
        'rgb': (r, g, b),
        'aux1': c1,
        'aux2': c2,
        'checksum_ok': (CHECK_BASE - mode - r - g - b - c1 - c2) & 0xFF == chk,
        'raw': bytes(blob[:7]),
    }


# ----------------------------------------------------------------------------
# DPI 表编码（0x449040 → 写 EEPROM 0x0C）
# ----------------------------------------------------------------------------

def encode_dpi_table(dpis: Sequence[int]) -> bytes:
    """DPI 档位表：每档 4 字节。

    0x449040：
        v14[0] = dpi & 0xFF
        v14[1] = (dpi >> 8) & 0xFF
        v14[2] = (dpi & 0x0F) | ((dpi >> 8 & 0x0F) << 4)      ← 半字节打包
        v14[3] = 0x55 - v14[2] - v14[1] - v14[0]
    实测：传入 [400,800] 时下发 08 07 00 00 0C 0A 90 01 10 B4 20 03 30 02 …
    """
    out = bytearray()
    for d in dpis:
        d = int(d)
        lo, hi = d & 0xFF, (d >> 8) & 0xFF
        nib = (d & 0x0F) | (((d >> 8) & 0x0F) << 4)
        out += bytes([lo, hi, nib & 0xFF, (CHECK_BASE - nib - hi - lo) & 0xFF])
    return bytes(out)


# ----------------------------------------------------------------------------
# 数据结构
# ----------------------------------------------------------------------------

@dataclass
class Status:
    """电量应答。布局 [真机]：[cmd, status, arg2, arg3, len, data…]"""
    battery: int          # 0..100
    charging: bool
    online: Optional[bool] = None    # 命令 0x03 的设备在线位
    raw: bytes = b""

    def __str__(self) -> str:
        t = "充电中" if self.charging else "电池供电"
        return f"电量 {self.battery}%  ({t})"


@dataclass
class Lighting:
    """灯光配置快照（全部来自 EEPROM 只读）。"""
    mode: Optional[dict] = None          # decode_led_mode_block 的结果
    brightness_step: Optional[int] = None  # EE 0x04，UI 档位
    speed_step: Optional[int] = None       # EE 0x0A
    onoff_raw: Optional[int] = None        # EE 0xAF，语义未确认
    dpi_led_raw: Optional[int] = None      # EE 0xB1
    dpi_color_raw: Optional[int] = None    # EE 0xA9
    logo_raw: Optional[int] = None         # EE 0xB3
    zones8: Optional[List[Tuple[int, int, int]]] = None
    offline: bool = False      # True = 读时设备不在线，EEPROM 读被固件拒绝
    raw: dict = field(default_factory=dict)

    def describe(self) -> str:
        if self.offline:
            return ('设备不在线（命令 0x03 的在线位 = 0）：固件拒绝 EEPROM 读。\n'
                    '动一下鼠标让它醒来，或用 `light --wait N` / `dump --wait N` 自动重试。')
        lines = []
        m = self.mode
        if m:
            r, g, b = m['rgb']
            lines.append("主控块 @0x%02X : %s" % (EE_LED_MODE_BLOCK, m['raw'].hex(' ')))
            lines.append("  模式     : UI%d %s（线上字节 %d）"
                         % (m['ui_mode'], m['mode_name'], m['online_mode']))
            lines.append("  主色     : RGB(%d, %d, %d)" % (r, g, b))
            lines.append("  辅色     : %d / %d" % (m['aux1'], m['aux2']))
            lines.append("  块校验   : %s" % ('OK' if m['checksum_ok'] else '错误'))
        else:
            lines.append("主控块 @0x%02X : 读取失败" % EE_LED_MODE_BLOCK)
        lines.append("亮度档 @0x%02X : %s" % (EE_LED_BRIGHT, self.brightness_step))
        lines.append("速度档 @0x%02X : %s" % (EE_LED_SPEED, self.speed_step))
        lines.append("开关   @0x%02X : %s（语义未确认，仅原始值）"
                     % (EE_LED_ONOFF, self.onoff_raw))
        lines.append("DPI 灯 @0x%02X : %s  颜色 @0x%02X : %s  LOGO @0x%02X : %s"
                     % (EE_LED_DPI_LED, self.dpi_led_raw,
                        EE_LED_DPI_COLOR, self.dpi_color_raw,
                        EE_LED_LOGO, self.logo_raw))
        if self.zones8:
            lines.append("8 分区色表 @0x%02X:" % EE_LED_RGB8)
            for i, c in enumerate(self.zones8):
                lines.append("  区 %d  %s" % (i, self._fmt_zone(c)))
        return '\n'.join(lines)

    @staticmethod
    def _fmt_zone(c) -> str:
        if c[0] < 0:
            return '校验错'
        return 'RGB(%3d, %3d, %3d)' % c


# ----------------------------------------------------------------------------
# 设备
# ----------------------------------------------------------------------------

class A950:
    """一个 A950 的 HID 会话。

    >>> dev = A950.open()          # 只读会话
    >>> dev.read_status()
    Status(battery=100, charging=False, ...)
    >>> dev.read_lighting().describe()

    写操作默认被禁止（`allow_write=False`）。要做写测试：
    >>> dev = A950.open(allow_write=True)
    """

    def __init__(self, tx, rx, transport: str = "unknown",
                 allow_write: bool = False, info: Optional[dict] = None):
        self.tx = tx
        self.rx = rx
        #: 兼容旧代码：dev 指向下行句柄
        self.dev = tx
        self.transport = transport
        self.allow_write = allow_write
        self.info = info or {}

    # -- 打开 ---------------------------------------------------------------
    @staticmethod
    def _enumerate(pid: Optional[int] = None) -> List[dict]:
        if hid is None:
            raise RuntimeError("需要 hidapi：pip install hidapi")
        return list(hid.enumerate(VENDOR_ID, pid) if pid is not None else hid.enumerate())

    @classmethod
    def open(cls, prefer: Optional[str] = None, allow_write: bool = False) -> "A950":
        """打开设备。prefer 可选 '24g' / 'bt'，只影响 PID 尝试顺序。"""
        if hid is None:
            raise RuntimeError("需要 hidapi：pip install hidapi")
        order = list(PID_ORDER)
        if prefer == 'bt' and len(order) > 1:
            order.reverse()

        last = None
        for pid in order:
            infos = cls._enumerate(pid)
            if not infos:
                continue
            for ci, ri in cls._candidate_pairs(infos):
                try:
                    tx = hid.device()
                    tx.open_path(ci['path'])
                    rx = tx if ri is ci else hid.device()
                    if ri is not ci:
                        rx.open_path(ri['path'])
                    rx.set_nonblocking(True)
                except Exception as e:
                    last = e
                    continue
                obj = cls(tx, rx, name_of(ci), allow_write, ci)
                if obj.probe():
                    return obj
                obj.close()
        raise RuntimeError(
            "没找到可用的 A950（VID=%#06x）。最后错误：%s\n"
            "无线鼠标休眠时只会响应 0x03/0x04 查询；请先动一下鼠标再试。"
            % (VENDOR_ID, last))

    @classmethod
    def _candidate_pairs(cls, infos: Sequence[dict]):
        """给出 (命令集合, 应答集合) 候选对。

        usage_page 可用时只给精确组合 [真机]：0xFF02 下行、0xFF01 上行。
        不可用时退化为两两组合，靠只读探针筛。
        """
        cmd = [d for d in infos if d.get('usage_page') == USAGE_PAGE_CMD]
        resp = [d for d in infos if d.get('usage_page') == USAGE_PAGE_RESP]
        if cmd and resp:
            return [(c, r) for c in cmd for r in resp]
        pairs = []
        for a in infos:
            for b in infos:
                if a is b:
                    continue
                pairs.append((a, b))
        # 最后兵：单一集合同时收发
        pairs += [(a, a) for a in infos]
        return pairs

    def probe(self, timeout: float = 0.25) -> bool:
        """只读探针：发一条电量查询，看能否在应答通道读到回帧。"""
        return self.transact(bytes([CMD_BATTERY]), timeout=timeout) is not None

    def close(self) -> None:
        for h in (self.tx, self.rx):
            try:
                h.close()
            except Exception:
                pass

    def __enter__(self):
        return self

    def __exit__(self, *a):
        self.close()

    # -- 收发 ---------------------------------------------------------------
    def _drain(self) -> None:
        """丢掉积压的旧应答，避免上一帧串到本次请求。"""
        for _ in range(32):
            try:
                if not self.rx.read(64):
                    return
            except Exception:
                return

    def send(self, frames: bytes) -> None:
        """按 17 字节一帧下发（多帧输入会自动切开）。写操作，需 allow_write。"""
        for i in range(0, len(frames), REPORT_LEN):
            frame = frames[i:i + REPORT_LEN]
            if len(frame) < REPORT_LEN:
                break
            self.tx.send_feature_report(frame)
            time.sleep(0.01)

    def transact(self, payload: bytes, timeout: float = 0.35,
                 expect: Optional[int] = None, retries: int = 1) -> Optional[bytes]:
        """下行一帧 payload，等上行应答，返回 15 字节 body。

        body 布局 [真机]：
            body[0]      命令回显
            body[1]      状态码（0 = 成功）
            body[2..3]   地址回显（EEPROM 读）
            body[4]      数据长度
            body[5..]    数据

        retries：失败重发次数。鼠标刚从休眠唤醒时会吞掉前一两条命令，
        OemDrv 自己也是轮询 50 次，这里给调用方留一个显式旋钮。
        """
        cmd = expect if expect is not None else payload[0]
        frame = build_frame(list(payload))
        for _ in range(max(1, retries)):
            self._drain()
            try:
                self.tx.send_feature_report(frame)
            except Exception:
                time.sleep(0.02)
                continue
            deadline = time.time() + timeout
            while time.time() < deadline:
                try:
                    raw = self.rx.read(64)
                except Exception:
                    time.sleep(0.005)
                    continue
                if not raw:
                    time.sleep(0.003)
                    continue
                body = parse_response(raw)
                if body is None or body[0] != cmd:
                    continue
                return body
        return None

    def request(self, cmd: int, timeout: float = 0.35) -> Optional[bytes]:
        """兼容旧接口：发一条不带参数的命令并等应答。"""
        return self.transact(bytes([cmd]), timeout=timeout)

    # -- 电量 ---------------------------------------------------------------
    def read_status(self, timeout: float = 0.35) -> Optional[Status]:
        """命令 0x04：body[5]=电量，body[6]=充电标志。

        [模拟] OemDrv 0x449520：`movzx eax, byte [esp+0x21]` / `[esp+0x22]`。
        [真机] 应答 `09 04 00 00 00 02 64 00 …` → len=2、电量 0x64=100、充电 0。
        """
        body = self.transact(bytes([CMD_BATTERY]), timeout=timeout)
        if body is None:
            return None
        return Status(battery=body[5], charging=bool(body[6]),
                      online=self.is_online(), raw=bytes(body))

    def is_online(self, timeout: float = 0.2) -> Optional[bool]:
        """命令 0x03：body[5] 为设备在线位 [真机：鼠标休眠时变 0]。"""
        body = self.transact(bytes([CMD_CONNECT]), timeout=timeout, retries=2)
        if body is None:
            return None
        return bool(body[5])

    def wait_online(self, seconds: float, poll: float = 0.5) -> bool:
        """等设备在线（EEPROM 读的前置条件）。seconds 内在线就返回 True。"""
        deadline = time.time() + max(0.0, seconds)
        while True:
            if self.is_online():
                return True
            if time.time() >= deadline:
                return False
            time.sleep(poll)

    def profile(self, timeout: float = 0.35) -> Optional[int]:
        body = self.transact(bytes([CMD_PROFILE]), timeout=timeout)
        return None if body is None else body[5]

    def handshake(self, timeout: float = 0.35) -> Optional[bytes]:
        return self.transact(bytes([CMD_HANDSHAKE, 0x00, 0x00, 0x00, 0x01]),
                             timeout=timeout)

    # -- EEPROM 读（只读） ---------------------------------------------------
    def read_eeprom(self, addr: int, length: int,
                    timeout: float = 0.35) -> Optional[bytes]:
        """按 ≤10 字节一包读回 EEPROM。设备不在线时直接返回 None。

        [真机] 应答 body = `08 00 <addrHi> <addrLo> <len> <data…>`，
        数据从 body[5] 起、共 body[4] 字节；单包 len 上限 10。
        [真机] 前提：命令 0x03 的在线位为 1；休眠时固件不应答 0x08。
        """
        if length <= 0:
            return b""
        out = bytearray()
        off = 0
        while off < length:
            piece = min(MAX_READ_CHUNK, length - off)
            cur = (addr + off) & 0xFFFF
            body = self.transact(
                bytes([CMD_EEPROM_READ, 0x00, (cur >> 8) & 0xFF, cur & 0xFF, piece]),
                timeout=timeout, retries=3)
            if body is None or body[1] != 0:
                return None
            if (body[2] << 8 | body[3]) != cur or body[4] != piece:
                return None
            out += bytes(body[5:5 + piece])
            off += piece
        return bytes(out)

    # -- 灯光只读 ------------------------------------------------------------
    def read_lighting(self, zones: bool = True) -> Lighting:
        """读回灯光配置：主控块、亮度、速度、开关位、8 分区色表。

        全部走命令 0x08，不写任何 EEPROM。
        先查一次在线位：不在线就直接返回 `Lighting(offline=True)`，
        避免做 7 次注定超时的 EEPROM 读。
        """
        light = Lighting()
        if self.is_online() is False:
            light.offline = True
            return light

        blk = self.read_eeprom(EE_LED_MODE_BLOCK, 7)
        if blk:
            light.raw['mode_block'] = blk
            light.mode = decode_led_mode_block(blk)

        single = {'bright': (EE_LED_BRIGHT, 'brightness_step'),
                  'speed': (EE_LED_SPEED, 'speed_step'),
                  'onoff': (EE_LED_ONOFF, 'onoff_raw'),
                  'dpi_led': (EE_LED_DPI_LED, 'dpi_led_raw'),
                  'dpi_color': (EE_LED_DPI_COLOR, 'dpi_color_raw'),
                  'logo': (EE_LED_LOGO, 'logo_raw')}
        for name, (addr, attr) in single.items():
            v = self.read_eeprom(addr, 1)
            light.raw[name] = v
            if v:
                setattr(light, attr, v[0])

        if zones:
            # [真机] 0x2C..0x4B 共 32 字节 = 8 组“R,G,B,0x55-R-G-B”，
            # 每组第 4 字节都等于 0x55-前3 字节和，已在真机快照上逐组校验通过；
            # 内容与 Cfg.ini 的 DC=255,0,0 0,0,255 0,255,0 255,255,0 255,0,255 完全对应。
            blob8 = self.read_eeprom(EE_LED_RGB8, 32)
            if blob8:
                light.raw['zones8'] = blob8
                light.zones8 = decode_led_table(blob8)
        return light

    # -- 灯光写（默认禁止） ---------------------------------------------------
    def _require_write(self) -> None:
        if not self.allow_write:
            raise PermissionError(
                "本会话为只读（allow_write=False）。"
                "要写 EEPROM 请显式 A950.open(allow_write=True) 或 CLI 加 --allow-write，"
                "并先 python code/cli.py dump 备份。")

    def set_led(self, mode: int, brightness: int, speed: int,
                rgb: Sequence[int] = (255, 0, 0),
                color_index: int = 0, color2_index: int = 0) -> None:
        self._require_write()
        self.send(encode_led_mode_packet(mode, brightness, speed, rgb,
                                        color_index, color2_index))

    def set_zones(self, colors: Sequence[Sequence[int]]) -> None:
        """写 8 分区 RGB 色表（EE 0x2C，8 组×4 字节）。

        [真机] 0x2C..0x4B 是唯一验证过的色表（内容与 Cfg.ini 的 DC= 五个颜色一一对应）。
        EE 0x60 不是色表，而是 12 条 4 字节按键/宏映射记录（与 Cfg.ini 的 KM=12 吻合），
        往那里写 RGB 会破坏按键映射。所以这里只接受 ≤8 个颜色。
        """
        self._require_write()
        if len(colors) > 8:
            raise ValueError('A950 只验证了 8 分区色表（EE 0x2C）；%d 个颜色会被拒绝，'
                             '以免写到 EE 0x60 的按键映射表。' % len(colors))
        self.send(make_eeprom_write(EE_LED_RGB8, encode_led_table(colors)))

    def set_led_onoff(self, on: bool) -> None:
        self._require_write()
        self.send(make_eeprom_write(EE_LED_ONOFF, bytes([1 if on else 0])))

    def set_dpi_table(self, dpis: Sequence[int], addr: Optional[int] = None) -> None:
        """写 DPI 档位表。

        [真机] EE 0x0C 已被 dump 否定（不是 4 字节分组、不符合自校验），
        真实地址未知。为了防止误写坏未知区域，这里**必须显式传 addr**，
        且调用方应先 dump 逐字节 diff 确认地址（见 docs/dpi.md）。
        """
        self._require_write()
        if addr is None:
            raise ValueError('DPI 表的 EEPROM 地址尚未确认（EE 0x0C 已被真机否定）。'
                             '确认后调用 set_dpi_table(dpis, addr=0x??)；'
                             '查法见 docs/dpi.md。')
        self.send(make_eeprom_write(addr, encode_dpi_table(dpis)))

    def write_eeprom(self, addr: int, blob: bytes) -> None:
        self._require_write()
        self.send(make_eeprom_write(addr, blob))


def name_of(info: dict) -> str:
    """从 hid 枚举项拼一个可读名字，如 '2.4G Wireless Receiver (PID 1074)'。"""
    prod = info.get('product_string') or ''
    if isinstance(prod, bytes):
        prod = prod.decode('utf-8', 'replace')
    pid = info.get('product_id')
    return ('%s (PID %04X)' % (prod, pid)) if prod else ('PID %04X' % pid)

