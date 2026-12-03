#!/usr/bin/env python3
"""
离线单元测试：只验证编解码，不需要真机。

运行：
    cd python && python3 tests/test_protocol.py
或：
    python3 -m pytest tests/ -v
"""

import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

from gamesir import c3_protocol as p  # noqa: E402


class TestFrame(unittest.TestCase):
    def test_frame_length_is_64(self):
        f = p.encode_frame(p.Cmd.BaseInfo, p.Action.Query)
        self.assertEqual(len(f), 64)
        self.assertEqual(f[0], 0x20)
        self.assertEqual(f[1], 0x00)
        self.assertEqual(f[2], 0x04)
        self.assertEqual(f[3], 0x24)          # 0x20+0x00+0x04
        self.assertTrue(all(b == 0 for b in f[4:]))

    def test_hid_write_bytes_prepends_report_id(self):
        b = p.build_baseinfo_query()
        self.assertEqual(len(b), 65)
        self.assertEqual(b[0], 0x00)
        self.assertEqual(b[:5].hex(), "0020000424")

    def test_known_vectors(self):
        """这些向量由官方 codec 的 JS 实现跑出（见 evidence/reference_frames.txt）。"""
        cases = {
            "0020000424": p.build_baseinfo_query()[:5].hex(),
            "0021000425": p.build_heartbeat()[:5].hex(),
            "002700042b": p.build_light_query()[:5].hex(),
            "003600043a": p.build_dongle_version_query()[:5].hex(),
            "00230105012a": p.build_raw_report(1)[:6].hex(),
            "002301050029": p.build_raw_report(0)[:6].hex(),
            "002702042d": p.build_light_reset()[:5].hex(),
            "0024000428": p.build_charge_sleep_query()[:5].hex(),
            "002600042a": p.build_report_rate_query()[:5].hex(),
            "003200050037": p.build_profile_query()[:6].hex(),
            "00320205023b": p.build_profile_select(2)[:6].hex(),
        }
        for expected, got in cases.items():
            self.assertEqual(expected, got, f"帧不匹配: expected {expected} got {got}")

    def test_light_write_vector(self):
        st = p.light_from_ui(mode_ui=2, hue=0x78, saturation=100, value=100,
                             brightness_percent=100, index=255)
        frame = p.build_light_write(st)
        # 官方 encodeLight + encodeFrame 的结果
        self.assertEqual(frame[:14].hex(), "0027010d02ff01780064640480fb")

    def test_checksum_roundtrip(self):
        payload = bytes([2, 0, 1, 0x5A, 0x00, 0x64, 0x64, 0x04, 0x80])
        f = p.encode_frame(p.Cmd.Light, p.Action.Write, payload)
        r = p.decode_frame(f)
        self.assertIsNotNone(r)
        self.assertTrue(r.checksum_valid)
        self.assertEqual(r.command, p.Cmd.Light)
        self.assertEqual(r.action, p.Action.Write)
        self.assertEqual(r.data, payload)

    def test_report_id_is_stripped(self):
        f = p.encode_frame(p.Cmd.BaseInfo, p.Action.Query, bytes(range(31)))
        r1 = p.decode_frame(f)
        r2 = p.decode_frame(b"\x00" + f)
        self.assertEqual(r1.data, r2.data)

    def test_bad_checksum_detected(self):
        f = bytearray(p.encode_frame(p.Cmd.Light, p.Action.Query))
        f[3] ^= 0xFF
        f[2] = 4
        r = p.decode_frame(bytes(f))
        self.assertIsNotNone(r)
        self.assertFalse(r.checksum_valid)

    def test_too_large_payload_rejected(self):
        with self.assertRaises(ValueError):
            p.encode_frame(0x20, 0x00, bytes(70))


class TestBaseInfo(unittest.TestCase):
    def test_decode_battery(self):
        raw = bytes.fromhex(
            "200023112233445566000105001001ea070a0e02005701010000000000000000000023")
        f = p.decode_frame(b"\x00" + raw)
        self.assertTrue(f.checksum_valid)
        info = p.decode_baseinfo(f.data)
        self.assertEqual(info.battery, 87)
        self.assertEqual(info.usb_connected, 1)
        self.assertTrue(info.charging)
        self.assertEqual(info.mac_str, "11:22:33:44:55:66")
        self.assertEqual(info.date_year, 2026)
        self.assertEqual(info.date_month, 10)
        self.assertEqual(info.date_day, 14)
        self.assertEqual(info.protocol_version, 2)

    def test_battery_offset_is_18(self):
        payload = bytearray(31)
        payload[18] = 0x37
        info = p.decode_baseinfo(bytes(payload))
        self.assertEqual(info.battery, 55)

    def test_usb_flag_offset_is_19(self):
        payload = bytearray(31)
        payload[19] = 1
        self.assertTrue(p.decode_baseinfo(bytes(payload)).charging)
        payload[19] = 0
        self.assertFalse(p.decode_baseinfo(bytes(payload)).charging)

    def test_short_payload_does_not_crash(self):
        info = p.decode_baseinfo(b"\x01\x02")
        self.assertEqual(info.battery, 0)


class TestFirmwareVersion(unittest.TestCase):
    def test_bcd(self):
        self.assertEqual(p.format_firmware_version(0x0110), "1.10")
        self.assertEqual(p.format_firmware_version(0x1100), "11.00")
        self.assertEqual(p.format_firmware_version(0x0021), "0.21")
        self.assertEqual(p.format_firmware_version(0x0234), "2.34")

    def test_invalid_nibble(self):
        self.assertEqual(p.format_firmware_version(0x0A0B), "0.00")
        self.assertEqual(p.format_firmware_version(-1), "0.00")


class TestLight(unittest.TestCase):
    def test_encode_layout(self):
        st = p.LightState(type=2, index=0, mode=1, hue=200, saturation=100,
                          value=100, brightness=2, speed=128)
        d = p.encode_light(st)
        self.assertEqual(len(d), 9)
        self.assertEqual(d[0], 2)
        self.assertEqual(d[1], 0)
        self.assertEqual(d[2], 1)
        self.assertEqual(int.from_bytes(d[3:5], "little"), 200)
        self.assertEqual(d[5:], bytes([100, 100, 2, 128]))

    def test_decode_roundtrip(self):
        st = p.LightState(type=2, index=1, mode=3, hue=359, saturation=50,
                          value=75, brightness=4, speed=200)
        self.assertEqual(p.decode_light(p.encode_light(st)), st)

    def test_ui_mode_mapping(self):
        self.assertEqual(p.UI_TO_PROTOCOL[0], p.LightMode.Disabled)
        self.assertEqual(p.UI_TO_PROTOCOL[1], p.LightMode.FollowBattery)
        self.assertEqual(p.UI_TO_PROTOCOL[2], p.LightMode.SingleColor)
        self.assertEqual(p.UI_TO_PROTOCOL[3], p.LightMode.Breathing)
        self.assertEqual(p.UI_TO_PROTOCOL[4], p.LightMode.Rainbow)

    def test_brightness_percent_to_gear(self):
        st = p.light_from_ui(brightness_percent=100)
        self.assertEqual(st.brightness, 4)
        st = p.light_from_ui(brightness_percent=50)
        self.assertEqual(st.brightness, 2)
        st = p.light_from_ui(brightness_percent=0)
        self.assertEqual(st.brightness, 0)
        self.assertEqual(st.brightness_percent, 0)

    def test_hue_clamped(self):
        st = p.light_from_ui(hue=999)
        self.assertEqual(st.hue, 359)

    def test_hsv_to_rgb(self):
        st = p.light_from_ui(2, hue=0, saturation=100, value=100)
        self.assertEqual(st.rgb(), (255, 0, 0))


class TestRgbReport(unittest.TestCase):
    def test_decode(self):
        # cmd=0xF6, count=3, 三颗灯珠
        body = bytes([0xF6, 0x03, 255, 0, 0, 0, 255, 0, 0, 0, 255])
        f = p.decode_frame(body.ljust(64, b"\x00"))
        self.assertIsNotNone(f)
        self.assertEqual(f.kind, "rgbReport")
        self.assertEqual(f.rgb_num, 3)
        self.assertEqual(f.leds[0], {"r": 255, "g": 0, "b": 0})
        self.assertEqual(f.leds[2], {"r": 0, "g": 0, "b": 255})


class TestInputReport(unittest.TestCase):
    def test_decode_len38(self):
        body = bytearray(38)
        body[0] = 0xF4
        body[1] = 0
        body[2] = 38
        body[4:8] = (0x0000000F).to_bytes(4, "little")
        body[8:10] = (100).to_bytes(2, "little", signed=True)
        cks = sum(body[:37]) & 0xFF
        body[37] = cks
        f = p.decode_frame(body.ljust(64, b"\x00"))
        self.assertIsNotNone(f)
        self.assertEqual(f.kind, "inputReport")
        self.assertEqual(f.input["key"], 0x0F)
        self.assertEqual(f.input["lx"], 100)

    def test_bad_checksum_rejected(self):
        body = bytearray(38)
        body[0] = 0xF4
        body[1] = 0
        body[2] = 38
        body[37] = 0xAA
        self.assertIsNone(p.decode_frame(body.ljust(64, b"\x00")))


class TestProfile(unittest.TestCase):
    def test_profile_switch(self):
        self.assertEqual(p.encode_profile_switch(2), b"\x02")
        self.assertEqual(p.decode_profile_switch(b"\x02"), {"cfg_idx": 2})
        with self.assertRaises(ValueError):
            p.decode_profile_switch(b"\x09")

    def test_profile_name_truncated_to_32_utf8(self):
        name = "A" * 40
        d = p.encode_profile_name(1, name)
        self.assertEqual(len(d), 33)
        self.assertEqual(p.decode_profile_name(d)["cfg_str"], "A" * 32)


if __name__ == "__main__":
    unittest.main(verbosity=2)
