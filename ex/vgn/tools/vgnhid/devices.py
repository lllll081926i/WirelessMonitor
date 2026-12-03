"""设备表 + HID 通道匹配。数据来自客户端 deviceList（161 条）。"""
import json, os
_HERE = os.path.dirname(os.path.abspath(__file__))
with open(os.path.join(_HERE, 'device_table.json'), encoding='utf-8') as f:
    DEVICES = json.load(f)

PROTOCOL_BY_TYPE = {
    # customDeviceType -> 协议实现模块
    # 注：proto_jd / proto_bytech / proto_sparklink_* 尚未提供实现模块，
    #     对应家族只能查帧（docs/04、docs/05），CLI 会返回「未实现」。
    'vgn-king': 'proto_fangge',      # reportId 32, 64B
    'vgn-f1-pm': 'proto_ea',         # reportId 8
    'vgn-y2': 'proto_ea',            # reportId 8
    'vgn-kc2': 'proto_kc2',          # reportId 179/181, 32B
    'vgn-ldMs': 'proto_ldms',        # reportId 160, 32B
    'vgn-ry-mouse': 'proto_jd',      # feature report, 0/64
    'vgn-byMs': 'proto_bytech',      # bytech SDK
    'yongjiaxin': 'proto_jc',        # reportId 0(64B) 带 0x55 头
    'yjxkeyboard': 'proto_td',       # reportId 240
    'arbit': 'proto_mn',             # reportId 0, 0x55 头
    'beiying': 'proto_beiying',      # reportId 9/19
    'weisheng': 'proto_ws',          # reportId 4
    'rongyuan': 'proto_kb_ry',       # reportId 0 feature（Neon75 系）
    'flash75': 'proto_sparklink_v1',
    'flashextreme': 'proto_sparklink_v2',
    'bykeyboard': 'proto_sparklink_by',
}


def by_vid_pid(vid, pid):
    return [d for d in DEVICES if d['vid'] == vid and d['pid'] == pid]


def protocol_for(vid, pid):
    hits = by_vid_pid(vid, pid)
    return PROTOCOL_BY_TYPE.get(hits[0]['type']) if hits else None


def filters():
    """WebHID / hidapi 枚举时使用的过滤条件。"""
    return [{'vendorId': d['vid'], 'productId': d['pid'],
             'usagePage': d['usage_page'], 'usage': d['usage']} for d in DEVICES]


def keyboard_devices():
    return [d for d in DEVICES if d['controller'] == 'deviceKeyboard']


def mouse_devices():
    return [d for d in DEVICES if d['controller'] == 'deviceMouse']
