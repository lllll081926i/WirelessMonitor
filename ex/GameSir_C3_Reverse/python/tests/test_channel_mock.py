#!/usr/bin/env python3
"""
离线集成测试：用假设备（MockHid）验证 C3Channel 的请求/响应匹配、校验、超时、心跳。

不需要真机、不需要 hidapi。运行：
    cd python && python3 tests/test_channel_mock.py
"""

import os
import sys
import threading
import time
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from gamesir import c3_hid
from gamesir import c3_protocol as p


class MockHid:
    """模拟一台 C3：收到 0x20 回电量，收到 0x27 回灯效，收到 0x36 回接收器版本。

    故意模拟"第一包是噪声/别的指令"的情况，验证 channel 会跳过不匹配的帧。
    """

    def __init__(self, battery=87, usb=1, firmware=0x0110, dongle=0x0A0B,
                 noise_first=False, drop_all=False):
        self.battery = battery
        self.usb = usb
        self.firmware = firmware
        self.dongle = dongle
        self.noise_first = noise_first
        self.drop_all = drop_all
        self.outbox = []
        self.lock = threading.Lock()
        self.written = []
        self.closed = False
        self.light = p.LightState(type=2, index=255, mode=1, hue=0,
                                  saturation=100, value=100, brightness=4, speed=128)
        self._pending_noise = noise_first

    # --- 被测代码会调用的两个方法 ---
    def write(self, data):
        data = bytes(data)
        self.written.append(data)
        if self.drop_all:
            return 0
        if len(data) != 65 or data[0] != 0x00:
            raise AssertionError(f"写入格式不对: len={len(data)} first={data[0]:#x}")
        frame = data[1:]
        cmd, act, length = frame[0], frame[1], frame[2]
        payload = frame[3:length - 1]
        with self.lock:
            if self._pending_noise:
                self._pending_noise = False
                # 先塞一条 0xF4 噪声，验证 channel 会跳过
                self.outbox.append(self._mk_private_input())
            resp = self._handle(cmd, act, payload)
            if resp is not None:
                self.outbox.append(resp)
        return 0

    def read(self, size=64, timeout_ms=0):
        deadline = time.time() + max(0, timeout_ms) / 1000.0
        while True:
            with self.lock:
                if self.outbox:
                    return self.outbox.pop(0)
            if time.time() >= deadline:
                return b""
            time.sleep(0.002)

    def close(self):
        self.closed = True

    # --- 造响应 ---
    def _mk_private_input(self):
        body = bytearray(38)
        body[0] = 0xF4
        body[1] = 0
        body[2] = 38
        body[37] = sum(body[:37]) & 0xFF
        return bytes(body)

    def _handle(self, cmd, act, payload):
        if cmd == p.Cmd.Heartbeat:
            return None  # 心跳官方不等响应
        if cmd == p.Cmd.BaseInfo:
            data = bytearray(31)
            data[0:6] = bytes([0x11, 0x22, 0x33, 0x44, 0x55, 0x66])
            data[6:8] = (0x0100).to_bytes(2, "little")
            data[8:10] = (0x0005).to_bytes(2, "little")
            data[10:12] = self.firmware.to_bytes(2, "little")
            data[12:14] = (2026).to_bytes(2, "little")
            data[14] = 10
            data[15] = 14
            data[16:18] = (2).to_bytes(2, "little")
            data[18] = self.battery
            data[19] = self.usb
            data[20] = 1
            return p.encode_frame(cmd, act, bytes(data))
        if cmd == p.Cmd.Light:
            if act == p.Action.Write:
                self.light = p.decode_light(payload)
            elif act == p.Action.Reset:
                self.light = p.LightState()
            return p.encode_frame(cmd, act, p.encode_light(self.light))
        if cmd == p.Cmd.DongleVersion:
            return p.encode_frame(cmd, act, self.dongle.to_bytes(2, "little"))
        if cmd == p.Cmd.RawReport:
            return p.encode_frame(cmd, act, bytes([payload[0] if payload else 0]))
        return p.encode_frame(cmd, act, b"\x00")


def make_channel(mock, **kw):
    return c3_hid.C3Channel(b"/dev/mock", hid_factory=lambda _p: mock, **kw)


class TestChannelAgainstMock(unittest.TestCase):
    def test_read_battery(self):
        mock = MockHid(battery=87, usb=1)
        with make_channel(mock) as ch:
            info = ch.get_base_info()
        self.assertEqual(info.battery, 87)
        self.assertTrue(info.charging)
        self.assertEqual(info.mac_str, "11:22:33:44:55:66")

    def test_battery_zero_and_not_charging(self):
        mock = MockHid(battery=0, usb=0)
        with make_channel(mock) as ch:
            info = ch.get_base_info()
        self.assertEqual(info.battery, 0)
        self.assertFalse(info.charging)

    def test_written_frame_is_65_bytes_with_report_id(self):
        mock = MockHid()
        with make_channel(mock) as ch:
            ch.get_base_info()
        first = mock.written[0]
        self.assertEqual(len(first), 65)
        self.assertEqual(first[:5], bytes([0x00, 0x20, 0x00, 0x04, 0x24]))

    def test_skips_noise_frames(self):
        """第一包是 0xF4 噪声，channel 必须跳过并拿到正确的 0x20 响应。"""
        mock = MockHid(battery=42, noise_first=True)
        with make_channel(mock) as ch:
            info = ch.get_base_info()
        self.assertEqual(info.battery, 42)

    def test_timeout_when_device_silent(self):
        mock = MockHid(drop_all=True)
        with make_channel(mock, timeout_ms=150) as ch:
            with self.assertRaises(TimeoutError):
                ch.get_base_info()

    def test_light_write_then_readback(self):
        mock = MockHid()
        with make_channel(mock) as ch:
            st = p.light_from_ui(mode_ui=2, hue=240, brightness_percent=75)
            got = ch.set_light(st)
            self.assertEqual(got.mode, p.LightMode.SingleColor)
            self.assertEqual(got.hue, 240)
            self.assertEqual(got.brightness, 3)   # 75% -> gear 3
            again = ch.get_light()
            self.assertEqual(again, got)

    def test_dongle_version(self):
        mock = MockHid(dongle=0x0A0B)
        with make_channel(mock) as ch:
            self.assertEqual(ch.get_dongle_version(), 0x0A0B)

    def test_heartbeat_is_sent_and_is_silent(self):
        mock = MockHid()
        with make_channel(mock) as ch:
            ch.start_heartbeat(interval_s=0.05)
            time.sleep(0.18)
            ch.stop_heartbeat()
        hb = [w for w in mock.written if w[:2] == bytes([0x00, 0x21])]
        self.assertGreaterEqual(len(hb), 2, "心跳应至少发出 2 次")
        self.assertEqual(hb[0][:5], bytes([0x00, 0x21, 0x00, 0x04, 0x25]))

    def test_close_called(self):
        mock = MockHid()
        ch = make_channel(mock)
        ch.open().close()
        self.assertTrue(mock.closed)


class TestDeviceTable(unittest.TestCase):
    def test_known_pairs(self):
        self.assertEqual(c3_hid.DEVICE_TABLE[(0x3537, 0x10ED)][0], "C3 / Cyclone 3")
        self.assertEqual(c3_hid.DEVICE_TABLE[(0x3537, 0x10EF)][1], "2.4G 接收器")

    def test_describe_unknown(self):
        self.assertIn("unknown", c3_hid.describe_device(0x1234, 0x5678))


if __name__ == "__main__":
    unittest.main(verbosity=2)
