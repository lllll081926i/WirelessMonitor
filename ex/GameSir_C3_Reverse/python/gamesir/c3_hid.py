"""
C3 HID 传输层：枚举设备、发请求、收响应（含心跳、超时、串行队列）。

依赖：hidapi（Python 包名 hid，pip install hid）
也支持传入自定义 transport（例如自己写好的 DLL 封装、或者 Android/USB 转发），
只要实现 write(bytes) / read(size, timeout_ms) / close()。

设备侧匹配规则（逆向自 main.js）：
  出厂 VID = 0x3537 (13623)
  C3  有线 pid 0x10ED (4333)   usagePage 0xFF7A (65402), usage 0x0001, interface 2
  C3  2.4G pid 0x10EF (4335)   同上（接收器同样暴露 FFB/配置复合接口）
  N3S 有线 pid 0x10E8 (4328) / 2.4G 0x10E9 (4329) 走同一套 C3 协议
  另有 T4N2 0x100F/0x1098、N2S 0x10BD/0x1141 也挂在同一 DLL 上，但字段布局按各自机型。
"""

from __future__ import annotations

import threading
import time
from typing import Callable, Dict, List, Optional

from . import c3_protocol as proto

# ---------------------------------------------------------------------------
# 设备表
# ---------------------------------------------------------------------------

VID_GAMESIR = 0x3537
C3_USAGE_PAGE = 0xFF7A           # 65402，配置/控制接口
C3_USAGE = 0x0001

DEVICE_TABLE = {
    # (vid, pid) -> (型号, 连接方式, 说明)
    # 依据：sapjoyuniapis.dll 中 push <pid> / push 0x3537 / push 0xFF7A 的三元组
    #       + main.js 设备配置表里的 ConfigModePid
    (0x3537, 0x10ED): ("C3 / Cyclone 3", "USB 有线", "配置接口 usagePage=0xFF7A usage=0x01"),
    (0x3537, 0x10EF): ("C3 / Cyclone 3", "2.4G 接收器", "配置接口 usagePage=0xFF7A usage=0x01"),
    (0x3537, 0x10E8): ("N3S", "USB 有线", "同 C3 协议族（createC3DeviceConfig）"),
    (0x3537, 0x10E9): ("N3S", "2.4G 接收器", "同 C3 协议族"),
    (0x3537, 0x100F): ("T4N2 / Nova 2 Lite", "USB 有线", "0x20 帧布局不同（旧协议）"),
    (0x3537, 0x1098): ("T4N2 / Nova 2 Lite", "2.4G 接收器", "同上"),
    (0x3537, 0x105A): ("T3XS", "USB 有线", "T3XS_Execute 协议"),
    (0x3537, 0x10BE): ("T3XS", "2.4G 接收器", "T3XS_Execute 协议"),
    (0x3537, 0x10BD): ("N2S", "2.4G 接收器", "N2S_Execute 协议"),
    (0x3537, 0x1141): ("N2S", "USB 有线", "N2S_Execute 协议"),
}


def describe_device(vid: int, pid: int) -> str:
    model, link, note = DEVICE_TABLE.get((vid, pid), ("unknown", "?", ""))
    return f"{model} [{link}] vid=0x{vid:04X} pid=0x{pid:04X} {note}".strip()


# ---------------------------------------------------------------------------
# 轻量 hidapi 封装
# ---------------------------------------------------------------------------


class HidDevice:
    """对 hid.device 的最小包装，屏蔽 report id / 长度差异。"""

    def __init__(self, path: bytes, read_size: int = 64):
        import hid  # 延迟导入，便于无设备环境下只做编解码
        self._hid = hid.device()
        self._hid.open_path(path)
        self._hid.set_nonblocking(False)
        self.path = path
        self.read_size = read_size

    # --- 基本 IO ---
    def write(self, data: bytes) -> int:
        return self._hid.write(list(data))

    def read(self, timeout_ms: int = 0) -> bytes:
        # hidapi 的 read 返回 list[int]；第 0 字节是 report id
        n = self._hid.read(self.read_size, timeout_ms)
        return bytes(n) if n else b""

    def read_feature(self, report_id: int, size: int = 64) -> bytes:
        return bytes(self._hid.get_feature_report(report_id, size))

    def close(self) -> None:
        try:
            self._hid.close()
        except Exception:
            pass


def enumerate_devices(include_all_gamesir: bool = True,
                      vendor_id: Optional[int] = VID_GAMESIR) -> List[Dict]:
    """列出 HID 接口，标注哪些符合 C3 协议特征。

    匹配策略（重要）：
        以 usagePage=0xFF7A + usage=0x0001 为主要判据，而不是死认 pid。
        这样无论 USB 有线 (0x10ED)、2.4G 接收器 (0x10EF)，还是蓝牙 HID
        若固件同样暴露了厂商自定义接口，都能被识别出来。
        pid 只用来说明「已知机型 / 连接方式」。
    """
    import hid
    out: List[Dict] = []
    raw = hid.enumerate() if vendor_id is None else hid.enumerate(vendor_id, 0)
    for d in raw:
        vid, pid = d["vendor_id"], d["product_id"]
        usage_page = d.get("usage_page")
        usage = d.get("usage")
        # 官方 C3 侧（isSupportedDevice / loadProfile）只按 usagePage 过滤，
        # 不检查 usage。这里把 usage == 1 作为"更精确"的次级判据：
        # 只要 usagePage 对上就算候选，usage != 1 时仍标记为可用（medium 置信）。
        is_cfg = (usage_page == C3_USAGE_PAGE)
        if not include_all_gamesir and not is_cfg:
            continue
        model, link, _note = DEVICE_TABLE.get((vid, pid), ("unknown", "?", ""))
        out.append({
            "path": d["path"],
            "vendor_id": vid,
            "product_id": pid,
            "product": d.get("product_string"),
            "manufacturer": d.get("manufacturer_string"),
            "serial": d.get("serial_number"),
            "interface": d.get("interface_number"),
            "usage_page": usage_page,
            "usage": usage,
            "is_c3_config_interface": is_cfg,
            "usage_matches": usage == C3_USAGE,
            "model": model,
            "link": link,
        })
    # 排序：上线 usagePage 命中且 usage==1 的排最前
    out.sort(key=lambda x: (not x["is_c3_config_interface"],
                            not x["usage_matches"],
                            x["product_id"],
                            x["interface"] or 0))
    return out


def find_c3_paths(vendor_id: Optional[int] = VID_GAMESIR) -> List[bytes]:
    """返回所有符合 C3 协议特征（usagePage 0xFF7A / usage 1）的接口 path。

    vendor_id 传 None 时扫描全系统，用于确认蓝牙通道是否换了 VID。
    """
    return [d["path"] for d in enumerate_devices(vendor_id=vendor_id)
            if d["is_c3_config_interface"]]


# ---------------------------------------------------------------------------
# 请求通道
# ---------------------------------------------------------------------------


class C3Channel:
    """一条 C3 控制通道：串行发请求 + 匹配响应 + 可选心跳。"""

    def __init__(self, path: bytes | str, timeout_ms: int = proto.REQUEST_TIMEOUT_MS,
                 hid_factory: Optional[Callable] = None, log: Optional[Callable] = None):
        self.path = path
        self.timeout_ms = timeout_ms
        self._factory = hid_factory or (lambda p: HidDevice(p))
        self._dev: Optional[HidDevice] = None
        self._lock = threading.Lock()
        self._hb_stop = threading.Event()
        self._hb_thread: Optional[threading.Thread] = None
        self.log = log or (lambda *a, **k: None)
        self.pending_frames: List[proto.Frame] = []

    # --- 生命周期 ---
    def open(self) -> "C3Channel":
        if self._dev is None:
            self._dev = self._factory(self.path)
        return self

    def close(self) -> None:
        self.stop_heartbeat()
        if self._dev is not None:
            self._dev.close()
            self._dev = None

    def __enter__(self):
        return self.open()

    def __exit__(self, *exc):
        self.close()

    # --- 底层收发 ---
    def _write(self, cmd: int, action: int, data: bytes = b"") -> None:
        if self._dev is None:
            raise RuntimeError("channel not open")
        frame = proto.hid_write_bytes(cmd, action, data)
        self.log("TX", frame.hex())
        n = self._dev.write(frame)
        if n is not None and n < 0:
            raise IOError(f"hid write failed: {n}")

    def _read_frames(self, until: Callable[[proto.Frame], bool], timeout_ms: int) -> Optional[proto.Frame]:
        deadline = time.time() + timeout_ms / 1000.0
        while time.time() < deadline:
            raw = self._dev.read(max(1, int((deadline - time.time()) * 1000)))
            if not raw:
                continue
            self.log("RX", raw.hex())
            f = proto.decode_frame(raw)
            if f is None:
                continue
            if until(f):
                return f
            self.pending_frames.append(f)
            if len(self.pending_frames) > 256:
                self.pending_frames = self.pending_frames[-128:]
        return None

    # --- 请求-响应 ---
    def request(self, cmd: int, action: int = proto.Action.Query,
                data: bytes = b"", timeout_ms: Optional[int] = None) -> proto.Frame:
        timeout_ms = timeout_ms or self.timeout_ms
        with self._lock:
            self._write(cmd, action, data)
            want_cmd, want_act = cmd, action
            # 心跳/查询同为 action 0x00，响应靠命令号区分
            f = self._read_frames(
                lambda fr: fr.kind == "response" and fr.command == want_cmd
                and fr.action == want_act and fr.checksum_valid,
                timeout_ms,
            )
            if f is None:
                raise TimeoutError(f"C3 command 0x{cmd:02X}/0x{action:02X} timeout ({timeout_ms} ms)")
            return f

    def request_any(self, cmd: int, action: int = proto.Action.Query,
                    data: bytes = b"", timeout_ms: Optional[int] = None) -> proto.Frame:
        """不校验 action 的宽松版本（部分固件回落 action 值不一样）。"""
        timeout_ms = timeout_ms or self.timeout_ms
        with self._lock:
            self._write(cmd, action, data)
            f = self._read_frames(
                lambda fr: fr.kind == "response" and fr.command == cmd and fr.checksum_valid,
                timeout_ms,
            )
            if f is None:
                raise TimeoutError(f"C3 command 0x{cmd:02X} timeout ({timeout_ms} ms)")
            return f

    # --- 心跳：官方 1000ms 一次，固件不回包也照发 ---
    def start_heartbeat(self, interval_s: float = proto.HEARTBEAT_INTERVAL_S) -> None:
        if self._hb_thread and self._hb_thread.is_alive():
            return
        self._hb_stop.clear()

        def _loop():
            while not self._hb_stop.wait(interval_s):
                try:
                    with self._lock:
                        self._write(proto.Cmd.Heartbeat, proto.Action.Notify, b"")
                        # 心跳响应不强制等待，顺手把队列里的输入报告清掉
                        self._dev.read(64, 0)
                except Exception as e:  # 设备拔出时静默退出
                    self.log("heartbeat-error", repr(e))
                    return

        self._hb_thread = threading.Thread(target=_loop, daemon=True)
        self._hb_thread.start()

    def stop_heartbeat(self) -> None:
        self._hb_stop.set()
        if self._hb_thread:
            self._hb_thread.join(timeout=2)
            self._hb_thread = None

    # --- 高层 API ---
    def get_base_info(self) -> proto.BaseInfo:
        f = self.request(proto.Cmd.BaseInfo, proto.Action.Query, proto.encode_baseinfo_request())
        return proto.decode_baseinfo(f.data)

    def get_battery(self) -> int:
        return self.get_base_info().battery

    def get_light(self) -> proto.LightState:
        f = self.request(proto.Cmd.Light, proto.Action.Query, b"")
        return proto.decode_light(f.data)

    def set_light(self, state: proto.LightState) -> proto.LightState:
        f = self.request(proto.Cmd.Light, proto.Action.Write, proto.encode_light(state))
        return proto.decode_light(f.data)

    def get_dongle_version(self) -> int:
        f = self.request(proto.Cmd.DongleVersion, proto.Action.Query, b"")
        return f.data[0] | (f.data[1] << 8) if len(f.data) >= 2 else 0

    def set_raw_report(self, enable: int = 1) -> int:
        f = self.request(proto.Cmd.RawReport, proto.Action.Write, proto.encode_enable(enable))
        return proto.decode_enable(f.data)["enable"]

    def drain_input_reports(self, seconds: float = 0.5) -> List[proto.Frame]:
        """开 RawReport 后，收集一段时间内的 0xF4 实时报告（含灯珠 0xF6）。"""
        out = []
        deadline = time.time() + seconds
        while time.time() < deadline:
            raw = self._dev.read(64, 100)
            if not raw:
                continue
            f = proto.decode_frame(raw)
            if f is not None:
                out.append(f)
        return out
