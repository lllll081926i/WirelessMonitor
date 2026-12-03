#!/usr/bin/env python3
"""
校验 protocol_spec.json 与代码实现是否一致（防止文档与代码漂移）。

检查项：
    1. JSON 可解析，关键字段齐全
    2. 每个 known_frames 的十六进制，都能被 c3_protocol 的 builder 复现
    3. 电量偏移在 spec / decode_baseinfo 之间一致
    4. 灯效模式映射表在 spec / c3_protocol 之间一致
    5. 时序常量一致

用法：
    cd python && python3 tests/test_spec_consistency.py
退出码非 0 表示文档与实现不一致。
"""

import json
import os
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "python"))

from gamesir import c3_protocol as p  # noqa: E402

SPEC_PATH = os.path.join(ROOT, "protocol_spec.json")

# 允许单独拷走 python/ 目录使用（此时没有 protocol_spec.json，跳过一致性校验）
if not os.path.exists(SPEC_PATH):
    raise unittest.SkipTest(
        f"未找到 {SPEC_PATH}；单独使用 python/ 目录时此文件可跳过")


def load_spec():
    with open(SPEC_PATH, encoding="utf-8") as f:
        return json.load(f)


class TestSpecConsistency(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.spec = load_spec()

    def test_top_level_keys(self):
        for k in ("name", "version", "source", "device", "frame", "commands",
                  "light_modes", "timing", "known_frames"):
            self.assertIn(k, self.spec, f"spec 缺少顶层字段 {k}")

    def test_frame_constants(self):
        f = self.spec["frame"]
        self.assertEqual(f["length"], p.FRAME_LENGTH)
        self.assertEqual(f["report_id_prefix"], "0x00")
        self.assertEqual(f["hid_write_total_length"], p.FRAME_LENGTH + 1)

    def test_timing_constants(self):
        t = self.spec["timing"]
        self.assertEqual(t["request_timeout_ms"], p.REQUEST_TIMEOUT_MS)
        self.assertEqual(int(t["heartbeat_interval_ms"]), int(p.HEARTBEAT_INTERVAL_S * 1000))

    def test_battery_offset_matches_code(self):
        fields = self.spec["commands"]["0x20"]["fields"]
        batt = next(x for x in fields if x.get("primary"))
        self.assertEqual(batt["name"], "battery")
        self.assertEqual(batt["offset"], 18)

        # 用代码验证：把 18 设成某值，解出来必须相等
        payload = bytearray(31)
        payload[18] = 77
        payload[19] = 1
        info = p.decode_baseinfo(bytes(payload))
        self.assertEqual(info.battery, 77)
        self.assertTrue(info.charging)

    def test_frame_offset_derivation(self):
        slices = self.spec["commands"]["0x20"]["frame_slices"]
        self.assertEqual(slices["battery_at_frame_offset"], 21)
        self.assertEqual(slices["usb_connected_at_frame_offset"], 22)
        # 3（帧头） + 18 = 21
        self.assertEqual(3 + 18, slices["battery_at_frame_offset"])

    def test_light_mode_maps(self):
        m = self.spec["light_modes"]
        self.assertEqual({int(k): v for k, v in m["ui_to_protocol"].items()},
                         p.UI_TO_PROTOCOL)
        self.assertEqual({int(k): v for k, v in m["protocol_to_ui"].items()},
                         p.PROTOCOL_TO_UI)

    def test_light_payload_length(self):
        self.assertEqual(self.spec["commands"]["0x27"]["payload_length"], 9)
        st = p.LightState()
        self.assertEqual(len(p.encode_light(st)), 9)

    def test_known_frames_reproducible(self):
        """spec 里每个已知报文，都必须能被 builder 精确复现。"""
        builders = {
            "baseinfo_query": p.build_baseinfo_query,
            "heartbeat": p.build_heartbeat,
            "light_query": p.build_light_query,
            "light_reset": p.build_light_reset,
            "dongle_version_query": p.build_dongle_version_query,
            "raw_report_on": lambda: p.build_raw_report(1),
            "raw_report_off": lambda: p.build_raw_report(0),
            "charge_sleep_query": p.build_charge_sleep_query,
            "report_rate_query": p.build_report_rate_query,
            "profile_query": p.build_profile_query,
            "profile_select_2": lambda: p.build_profile_select(2),
            "light_write_red_all": lambda: p.build_light_write(
                p.light_from_ui(2, hue=0, saturation=100, value=100,
                                brightness_percent=100, index=255, speed=128)),
        }
        known = self.spec["known_frames"]
        for name, fn in builders.items():
            self.assertIn(name, known, f"spec.known_frames 缺少 {name}")
            expected = known[name].lower()
            got = fn()
            body = got[:1 + got[3]].hex()      # report id + length 字节
            self.assertEqual(expected, body, f"{name} 报文与 spec 不一致")

    def test_command_numbers(self):
        cmds = self.spec["commands"]
        pairs = {
            "0x20": p.Cmd.BaseInfo, "0x21": p.Cmd.Heartbeat,
            "0x22": p.Cmd.EnterUpgrade, "0x23": p.Cmd.RawReport,
            "0x24": p.Cmd.ChargeSleep, "0x25": p.Cmd.Calibration,
            "0x26": p.Cmd.ReportRate, "0x27": p.Cmd.Light,
            "0x28": p.Cmd.Vibration, "0x29": p.Cmd.DpadDiagonalLock,
            "0x2A": p.Cmd.FineCalibration, "0x2B": p.Cmd.KeyMapping,
            "0x2C": p.Cmd.Motion, "0x2D": p.Cmd.Stick,
            "0x2E": p.Cmd.StickCenter, "0x2F": p.Cmd.Macro,
            "0x30": p.Cmd.Trigger, "0x31": p.Cmd.DpadStickSwap,
            "0x32": p.Cmd.ProfileSwitch, "0x33": p.Cmd.ProfileName,
            "0x34": p.Cmd.ComboKeyTurbo, "0x35": p.Cmd.KeyMappingBatch,
            "0x36": p.Cmd.DongleVersion, "0xF4": p.Cmd.PrivateInputReport,
            "0xF5": p.Cmd.KeyMappingBatchReport, "0xF6": p.Cmd.RgbColorReport,
        }
        for key, expected in pairs.items():
            self.assertIn(key, cmds, f"spec.commands 缺少 {key}")
            self.assertEqual(int(key, 16), expected, f"{key} 指令号不一致")
            self.assertEqual(cmds[key]["dec"], expected, f"{key} dec 字段不一致")

    def test_device_ids(self):
        dev = self.spec["device"]
        self.assertEqual(int(dev["vendor_id"], 16), 0x3537)
        self.assertEqual(dev["vendor_id_dec"], 0x3537)
        self.assertEqual(int(dev["usage_page"], 16), 0xFF7A)
        self.assertEqual(dev["usage_page_dec"], 0xFF7A)
        pids = {int(x["pid"], 16) for x in dev["known_products"]}
        self.assertEqual(pids, {0x10ED, 0x10EF, 0x10E8, 0x10E9})

    def test_private_input_layout(self):
        f4 = self.spec["commands"]["0xF4"]
        self.assertEqual(f4["total_length"], p.PRIVATE_INPUT_LEN)
        fields = {x["name"]: x for x in f4["fields"]}
        self.assertEqual(fields["checksum"]["offset"], 37)
        self.assertEqual(fields["key"]["offset"], 4)
        self.assertEqual(fields["key_raw"]["offset"], 32)


if __name__ == "__main__":
    unittest.main(verbosity=2)
