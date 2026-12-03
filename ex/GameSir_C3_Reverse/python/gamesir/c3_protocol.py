"""
GameSir C3 系列私有 HID 协议（纯 Python 实现，无第三方依赖）。

协议来源：GameSir Connect 1.17.5 (Electron) 的 dist/electron/main.js
          —— 模块 r(202) "C3 codec" + 模块 r(48) "C3 enums"
提取位置见 evidence/01_c3_enums.js 与 evidence/02_c3_codec.js。

帧格式（64 字节定长，写设备时前面再补 1 字节 report id = 0x00）：

    off  0 : command        指令号
    off  1 : action         动作/子命令
    off  2 : length         = 载荷长度 + 4（含 cmd/act/len/checksum）
    off  3 : data[...]      载荷
    off  len-1 : checksum   = (sum(frame[0 : len-1]) & 0xFF)
    其余字节补 0x00，总长固定 64

本模块只做「编解码」，不做 IO。IO 见 c3_hid.py。
"""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import List, Optional

# --------------------------------------------------------------------------
# 常量
# --------------------------------------------------------------------------

FRAME_LENGTH = 64          # 定长帧
REPORT_ID = 0x00           # 写设备时前置的 report id
REQUEST_TIMEOUT_MS = 1800  # 官方请求超时
HEARTBEAT_INTERVAL_S = 1.0 # 官方心跳间隔（1000 ms）


class Cmd:
    """C3_COMMAND —— 指令号（main.js 模块 r(48)）"""

    BaseInfo = 0x20            # 32  基础信息（含电量）
    Heartbeat = 0x21           # 33  心跳
    EnterUpgrade = 0x22        # 34  进入升级
    RawReport = 0x23           # 35  原始输入报告开关
    ChargeSleep = 0x24         # 36  充电休眠
    Calibration = 0x25         # 37  校准
    ReportRate = 0x26          # 38  回报率
    Light = 0x27               # 39  灯光
    Vibration = 0x28           # 40  震动
    DpadDiagonalLock = 0x29    # 41  十字键斜向锁
    FineCalibration = 0x2A     # 42  精细校准
    KeyMapping = 0x2B          # 43  按键映射
    Motion = 0x2C              # 44  体感
    Stick = 0x2D               # 45  摇杆
    StickCenter = 0x2E         # 46  摇杆中心
    Macro = 0x2F               # 47  宏
    Trigger = 0x30             # 48  扳机
    DpadStickSwap = 0x31       # 49  十字键/摇杆互换
    ProfileSwitch = 0x32       # 50  配置切换
    ProfileName = 0x33         # 51  配置名
    ComboKeyTurbo = 0x34       # 52  组合键连发
    KeyMappingBatch = 0x35     # 53  批量按键映射
    DongleVersion = 0x36       # 54  接收器版本
    PrivateInputReport = 0xF4  # 244 私有输入报告（按键/摇杆实时值）
    KeyMappingBatchReport = 0xF5  # 245 批量映射上报
    RgbColorReport = 0xF6      # 246 灯珠实际颜色上报


class Action:
    """C3_ACTION —— 动作号"""

    Query = 0x00               # 读
    Notify = 0x00              # 心跳用（与 Query 同值）
    Write = 0x01               # 写
    Reset = 0x02               # 复位
    Test = 0x03                # 测试（震动）
    StartRecording = 0x03      # 开始录制（宏）
    StopRecording = 0x04       # 停止录制（宏）
    RecordingCompleted = 0x05  # 录制完成（上报）
    SelectProfileDataAccess = 0x02  # 选中某配置页做数据访问（与 Reset 同值）


class LightMode:
    """C3_LIGHT_MODE —— 协议层灯效模式"""

    Disabled = 0
    SingleColor = 1
    Breathing = 2
    Rainbow = 3
    Colorful = 4
    FollowBattery = 5


# 界面层灯效模式（0/2/3/4/1）与协议层互相映射，官方 lightingFeature 的映射表：
UI_TO_PROTOCOL = {
    0: LightMode.Disabled,      # Disabled
    1: LightMode.FollowBattery, # FollowBattery
    2: LightMode.SingleColor,   # SingleColor
    3: LightMode.Breathing,     # Breathing
    4: LightMode.Rainbow,       # Rainbow
}
PROTOCOL_TO_UI = {
    LightMode.Disabled: 0,
    LightMode.SingleColor: 2,
    LightMode.Breathing: 3,
    LightMode.Rainbow: 4,
    LightMode.Colorful: 4,       # Colorful 在界面上并入 Rainbow
    LightMode.FollowBattery: 1,
}


class ProfileIndex:
    """C3_PROFILE_INDEX —— 设备内配置槽"""

    Profile1 = 0
    Profile2 = 1
    Profile3 = 2
    Profile4 = 3
    Shift = 4


# --------------------------------------------------------------------------
# 帧编解码
# --------------------------------------------------------------------------


def encode_frame(cmd: int, action: int, data: bytes | bytearray | List[int] = b"") -> bytes:
    """构造 64 字节协议帧（不含 report id）。"""
    payload = bytes(data)
    length = len(payload) + 4
    if length > FRAME_LENGTH:
        raise ValueError(f"C3 frame too large: {length} > {FRAME_LENGTH}")
    buf = bytearray(FRAME_LENGTH)
    buf[0] = cmd & 0xFF
    buf[1] = action & 0xFF
    buf[2] = length & 0xFF
    buf[3:3 + len(payload)] = payload
    checksum = 0
    for b in buf[:length - 1]:
        checksum = (checksum + b) & 0xFF
    buf[length - 1] = checksum
    return bytes(buf)


def hid_write_bytes(cmd: int, action: int, data: bytes | bytearray | List[int] = b"") -> bytes:
    """构造真正写给 HID 的字节流：report id 0x00 + 64 字节帧 = 65 字节。"""
    return bytes([REPORT_ID]) + encode_frame(cmd, action, data)


def _strip_report_id(raw: bytes) -> bytes:
    """输入报告可能带前导 report id。官方 decodeFrame 用「已知指令号」判断是否剥离。"""
    if not raw:
        return raw
    known = {
        Cmd.BaseInfo, Cmd.Heartbeat, Cmd.EnterUpgrade, Cmd.RawReport, Cmd.ChargeSleep,
        Cmd.Calibration, Cmd.ReportRate, Cmd.Light, Cmd.Vibration, Cmd.DpadDiagonalLock,
        Cmd.FineCalibration, Cmd.KeyMapping, Cmd.Motion, Cmd.Stick, Cmd.StickCenter,
        Cmd.Macro, Cmd.Trigger, Cmd.DpadStickSwap, Cmd.ProfileSwitch, Cmd.ProfileName,
        Cmd.ComboKeyTurbo, Cmd.KeyMappingBatch, Cmd.DongleVersion,
        Cmd.PrivateInputReport, Cmd.KeyMappingBatchReport, Cmd.RgbColorReport,
    }
    if raw[0] == 0x00 and len(raw) > 1 and raw[1] in known:
        return raw[1:]
    return raw


@dataclass
class Frame:
    command: int
    action: int
    length: int
    data: bytes
    checksum: int
    checksum_valid: bool
    raw: bytes
    kind: str = "response"

    def __repr__(self) -> str:  # 便于日志
        return (f"<Frame cmd=0x{self.command:02X} act=0x{self.action:02X} "
                f"len={self.length} data={self.data.hex()} cksum_ok={self.checksum_valid}>")


def decode_frame(raw: bytes | bytearray) -> Optional[Frame]:
    """解析一条输入报告；不是合法帧时返回 None。"""
    t = _strip_report_id(bytes(raw))
    if not t:
        return None

    if t[0] == Cmd.RgbColorReport:
        return decode_rgb_report(t)
    if t[0] == Cmd.PrivateInputReport:
        return decode_private_input_report(t)
    if t[0] == Cmd.KeyMappingBatchReport:
        return decode_keymapping_batch_report(t)

    length = t[2] if len(t) > 2 else 0
    if length < 4 or length > len(t) or length > FRAME_LENGTH:
        return None
    checksum = 0
    for b in t[:length - 1]:
        checksum = (checksum + b) & 0xFF
    return Frame(
        command=t[0],
        action=t[1],
        length=length,
        data=t[3:length - 1],
        checksum=t[length - 1],
        checksum_valid=(checksum == t[length - 1]),
        raw=t[:length],
    )


# --------------------------------------------------------------------------
# 各指令的载荷编解码
# --------------------------------------------------------------------------


def _u8(b: bytes, off: int, default: int = 0) -> int:
    return b[off] if off < len(b) else default


def _u16(b: bytes, off: int, default: int = 0) -> int:
    return int.from_bytes(b[off:off + 2], "little") if off + 2 <= len(b) else default


def _i16(b: bytes, off: int, default: int = 0) -> int:
    return int.from_bytes(b[off:off + 2], "little", signed=True) if off + 2 <= len(b) else default


def _u32(b: bytes, off: int, default: int = 0) -> int:
    return int.from_bytes(b[off:off + 4], "little") if off + 4 <= len(b) else default


def _clamp(v, lo, hi, default=0):
    try:
        v = int(v)
    except (TypeError, ValueError):
        return default
    return max(lo, min(hi, v))


# ---- 0x20 BaseInfo：电量就在这里 -------------------------------------------

@dataclass
class BaseInfo:
    mac: List[int] = field(default_factory=list)
    hardware_version: int = 0
    bluetooth_version: int = 0
    firmware_version: int = 0
    date_year: int = 0
    date_month: int = 0
    date_day: int = 0
    protocol_version: int = 0
    battery: int = 0            # 0..100 电量百分比
    usb_connected: int = 0      # 1 = USB/充电底座在位，0 = 电池供电
    device_id: int = 0
    jointly_flag: int = 0
    system_layout: int = 0
    uuid: List[int] = field(default_factory=list)

    @property
    def charging(self) -> bool:
        return bool(self.usb_connected)

    @property
    def firmware_str(self) -> str:
        return format_firmware_version(self.firmware_version)

    @property
    def mac_str(self) -> str:
        return ":".join(f"{b:02X}" for b in self.mac)


def encode_baseinfo_request() -> bytes:
    """BaseInfo 查询无载荷（官方 encodeBaseInfoRequest = Buffer.alloc(0)）。"""
    return b""


def decode_baseinfo(data: bytes) -> BaseInfo:
    """31 字节响应载荷：
       0..5   MAC
       6..7   硬件版本 u16LE
       8..9   蓝牙版本 u16LE
       10..11 固件版本 u16LE
       12..13 年份 u16LE, 14 月, 15 日
       16..17 协议版本 u16LE
       18     电量 0..100
       19     USB 在位 0/1
       20     设备 ID
       21     联名标志
       22     系统布局
       23..30 UUID(8)
    """
    b = bytes(data)
    return BaseInfo(
        mac=list(b[0:6]),
        hardware_version=_u16(b, 6),
        bluetooth_version=_u16(b, 8),
        firmware_version=_u16(b, 10),
        date_year=_u16(b, 12),
        date_month=_u8(b, 14),
        date_day=_u8(b, 15),
        protocol_version=_u16(b, 16),
        battery=_u8(b, 18),
        usb_connected=_u8(b, 19),
        device_id=_u8(b, 20),
        jointly_flag=_u8(b, 21),
        system_layout=_u8(b, 22),
        uuid=list(b[23:31]),
    )


def format_firmware_version(v: int) -> str:
    """官方 formatFirmwareVersion：每 4 bit 一位十进制，形如 1.10。"""
    if not isinstance(v, int) or v < 0 or v > 0xFFFF:
        return "0.00"
    for shift in range(0, 16, 4):
        if (v >> shift) & 0xF > 9:
            return "0.00"
    major = 10 * ((v >> 12) & 0xF) + ((v >> 8) & 0xF)
    minor = 10 * ((v >> 4) & 0xF) + (v & 0xF)
    return f"{major}.{minor:02d}"


# ---- 0x27 Light：灯光内容 --------------------------------------------------

@dataclass
class LightState:
    type: int = 2          # 2 = 彩色灯（RGB），其它值由固件定义
    index: int = 255       # 0 左 / 1 右 / 255 全部
    mode: int = 0          # 协议层 LightMode
    hue: int = 0           # 0..359
    saturation: int = 0    # 0..100
    value: int = 100       # 0..100（HSV 的 V）
    brightness: int = 0    # 0..4（百分比 / 25）
    speed: int = 128       # 0..255

    @property
    def brightness_percent(self) -> int:
        return self.brightness * 25

    def rgb(self) -> tuple[int, int, int]:
        """把 HSV 换成 RGB，便于和 0xF6 灯珠上报做比对。"""
        import colorsys
        r, g, b = colorsys.hsv_to_rgb(self.hue / 360.0,
                                      self.saturation / 100.0,
                                      self.value / 100.0)
        return (round(r * 255), round(g * 255), round(b * 255))


def encode_light(state: LightState) -> bytes:
    """9 字节：type, index, mode, hue(u16LE), sat, val, brightness, speed"""
    buf = bytearray(9)
    buf[0] = _clamp(state.type, 0, 255, 0)
    buf[1] = _clamp(state.index, 0, 255, 255)
    buf[2] = _clamp(state.mode, 0, 255, 0)
    buf[3:5] = _clamp(state.hue, 0, 359, 0).to_bytes(2, "little")
    buf[5] = _clamp(state.saturation, 0, 100, 100)
    buf[6] = _clamp(state.value, 0, 100, 100)
    buf[7] = _clamp(state.brightness, 0, 4, 4)
    buf[8] = _clamp(state.speed, 0, 255, 128)
    return bytes(buf)


def decode_light(data: bytes) -> LightState:
    b = bytes(data)
    return LightState(
        type=_u8(b, 0),
        index=_u8(b, 1, 255),
        mode=_u8(b, 2),
        hue=_u16(b, 3),
        saturation=_u8(b, 5),
        value=_u8(b, 6),
        brightness=_u8(b, 7),
        speed=_u8(b, 8),
    )


def light_from_ui(mode_ui: int = 2, hue: int = 0, saturation: int = 100,
                  value: int = 100, brightness_percent: int = 100,
                  speed: int = 128, index: int = 255, type_: int = 2) -> LightState:
    """按界面语义（0 关闭 / 1 跟随电量 / 2 单色 / 3 呼吸 / 4 彩虹）构造灯光状态。"""
    return LightState(
        type=type_,
        index=index,
        mode=UI_TO_PROTOCOL.get(_clamp(mode_ui, 0, 4, 2), LightMode.SingleColor),
        hue=_clamp(hue, 0, 359, 0),
        saturation=_clamp(saturation, 0, 100, 100),
        value=_clamp(value, 0, 100, 100),
        brightness=_clamp(round(_clamp(brightness_percent, 0, 100, 100) / 25), 0, 4, 4),
        speed=_clamp(speed, 0, 255, 128),
    )


# ---- 其它指令 --------------------------------------------------------------

def encode_enable(enable: int) -> bytes:
    """RawReport / DpadDiagonalLock / DpadStickSwap 通用单字节开关。"""
    return bytes([_clamp(enable, 0, 255, 0)])


def decode_enable(data: bytes) -> dict:
    return {"enable": _u8(bytes(data), 0)}


def encode_charge_sleep(sleep_time_min: int = 10, charge_base_enable: int = 0) -> bytes:
    return bytes([_clamp(sleep_time_min, 0, 255, 10), _clamp(charge_base_enable, 0, 255, 0)])


def decode_charge_sleep(data: bytes) -> dict:
    b = bytes(data)
    return {"sleep_time_min": _u8(b, 0), "charge_base_enable": _u8(b, 1)}


def encode_report_rate(rate_hz: int) -> bytes:
    return _clamp(rate_hz, 0, 65535, 0).to_bytes(2, "little")


def decode_report_rate(data: bytes) -> dict:
    return {"rate_hz": _u16(bytes(data), 0)}


def encode_profile_switch(cfg_idx: int) -> bytes:
    return bytes([_clamp(cfg_idx, 0, 4, 0)])


def decode_profile_switch(data: bytes) -> dict:
    b = bytes(data)
    if len(b) != 1 or b[0] > 4:
        raise ValueError(f"invalid profile switch response: {b.hex()}")
    return {"cfg_idx": b[0]}


def decode_result(data: bytes) -> dict:
    return {"result": _u8(bytes(data), 0)}


def decode_dongle_version(data: bytes) -> dict:
    return {"dongle_version": _u16(bytes(data), 0)}


def encode_profile_name(cfg_idx: int, name: str) -> bytes:
    buf = bytearray(33)
    buf[0] = _clamp(cfg_idx, 0, 4, 0)
    raw = name.encode("utf-8")[:32]
    buf[1:1 + len(raw)] = raw
    return bytes(buf)


def decode_profile_name(data: bytes) -> dict:
    b = bytes(data)
    return {
        "cfg_idx": _u8(b, 0),
        "cfg_str": b[1:33].decode("utf-8", "replace").replace("\x00", "").strip(),
    }


# ---- 0xF6 RgbColorReport：设备实际灯珠颜色（验证灯效是否生效） --------------

def decode_rgb_report(raw: bytes) -> Optional[Frame]:
    t = _strip_report_id(bytes(raw))
    if not t or t[0] != Cmd.RgbColorReport:
        return None
    num = _u8(t, 1)
    count = min(num, (len(t) - 2) // 3)
    leds = [{"r": t[2 + 3 * i], "g": t[3 + 3 * i], "b": t[4 + 3 * i]} for i in range(count)]
    f = Frame(command=Cmd.RgbColorReport, action=0, length=len(t), data=t[1:],
              checksum=0, checksum_valid=True, raw=t, kind="rgbReport")
    f.leds = leds          # 动态附加字段
    f.rgb_num = num
    return f


# ---- 0xF4 PrivateInputReport：实时按键 / 摇杆 -------------------------------

PRIVATE_INPUT_LEN = 38


def decode_private_input_report(raw: bytes) -> Optional[Frame]:
    t = _strip_report_id(bytes(raw))
    if len(t) < PRIVATE_INPUT_LEN or t[1] != 0 or t[2] != PRIVATE_INPUT_LEN:
        return None
    checksum = 0
    for b in t[:PRIVATE_INPUT_LEN - 1]:
        checksum = (checksum + b) & 0xFF
    if checksum != t[PRIVATE_INPUT_LEN - 1]:
        return None
    off = 4
    key = _u32(t, off); off += 4
    lx = _i16(t, off); off += 2
    ly = _i16(t, off); off += 2
    rx = _i16(t, off); off += 2
    ry = _i16(t, off); off += 2
    lt = _u8(t, off); off += 1
    rt = _u8(t, off); off += 1
    profile = _u8(t, off); off += 1
    record_key = _u8(t, off); off += 1
    sw_version = _u16(t, off); off += 2
    lx_raw = _i16(t, off); off += 2
    ly_raw = _i16(t, off); off += 2
    rx_raw = _i16(t, off); off += 2
    ry_raw = _i16(t, off); off += 2
    lt_raw = _u8(t, off); off += 1
    rt_raw = _u8(t, off); off += 1
    key_raw = _u32(t, off); off += 4
    change_sum = _u8(t, off)

    f = Frame(command=Cmd.PrivateInputReport, action=t[1], length=t[2], data=t[3:],
              checksum=t[PRIVATE_INPUT_LEN - 1], checksum_valid=True, raw=t,
              kind="inputReport")
    f.input = {
        "key": key, "lx": lx, "ly": ly, "rx": rx, "ry": ry, "lt": lt, "rt": rt,
        "profile": profile, "record_key": record_key, "software_version": sw_version,
        "lx_raw": lx_raw, "ly_raw": ly_raw, "rx_raw": rx_raw, "ry_raw": ry_raw,
        "lt_raw": lt_raw, "rt_raw": rt_raw, "key_raw": key_raw,
        "change_sum": change_sum,
    }
    return f


# ---- 0xF5 KeyMappingBatchReport -------------------------------------------

def decode_keymapping_batch_report(raw: bytes) -> Optional[Frame]:
    t = _strip_report_id(bytes(raw))
    if len(t) < 11:
        return None
    d = t[1:11]
    mapping = {
        "key_id": _u8(d, 0),
        "mapping_id": _u8(d, 1),
        "map": [
            {"map_mode": _u8(d, 2), "map_key_id": _u8(d, 3)},
            {"map_mode": _u8(d, 4), "map_key_id": _u8(d, 5)},
            {"map_mode": _u8(d, 6), "map_key_id": _u8(d, 7)},
        ],
        "turbo_times": _u8(d, 8),
        "toggle": _u8(d, 9),
    }
    f = Frame(command=Cmd.KeyMappingBatchReport, action=0, length=len(t), data=d,
              checksum=0, checksum_valid=True, raw=t[:11], kind="keyMappingReport")
    f.mapping = mapping
    return f


# --------------------------------------------------------------------------
# 便捷构造：最长用的几条请求
# --------------------------------------------------------------------------


def build_baseinfo_query() -> bytes:
    """读电量/基础信息：整帧 = 20 00 04 24（写设备时前缀 00）。"""
    return hid_write_bytes(Cmd.BaseInfo, Action.Query, encode_baseinfo_request())


def build_heartbeat() -> bytes:
    """心跳：21 00 04 25。"""
    return hid_write_bytes(Cmd.Heartbeat, Action.Notify, b"")


def build_light_query() -> bytes:
    """读灯光：27 00 04 2B。"""
    return hid_write_bytes(Cmd.Light, Action.Query, b"")


def build_light_write(state: LightState) -> bytes:
    """写灯光：27 01 0D + 9 字节载荷 + 校验。"""
    return hid_write_bytes(Cmd.Light, Action.Write, encode_light(state))


def build_light_reset() -> bytes:
    return hid_write_bytes(Cmd.Light, Action.Reset, b"")


def build_dongle_version_query() -> bytes:
    """读接收器版本：36 00 04 3A。"""
    return hid_write_bytes(Cmd.DongleVersion, Action.Query, b"")


def build_raw_report(enable: int = 1) -> bytes:
    """开/关私有输入报告：23 01 05 XX + 校验。"""
    return hid_write_bytes(Cmd.RawReport, Action.Write, encode_enable(enable))


def build_charge_sleep_query() -> bytes:
    """读休眠/底座充电设置：24 00 04 28。"""
    return hid_write_bytes(Cmd.ChargeSleep, Action.Query, b"")


def build_report_rate_query() -> bytes:
    """读回报率：26 00 04 2A。"""
    return hid_write_bytes(Cmd.ReportRate, Action.Query, b"")


def build_profile_query() -> bytes:
    """读当前配置槽：32 00 05 00 37。"""
    return hid_write_bytes(Cmd.ProfileSwitch, Action.Query, encode_profile_switch(0))


def build_profile_select(cfg_idx: int) -> bytes:
    """选中配置槽做后续配置读写：32 02 05 XX + 校验。"""
    return hid_write_bytes(Cmd.ProfileSwitch, Action.SelectProfileDataAccess,
                           encode_profile_switch(cfg_idx))


def build_heartbeat_only() -> bytes:
    """等同 build_heartbeat()，语义更明确的别名。"""
    return build_heartbeat()
