"""
GameSir C3 / Cyclone 3 私有 HID 协议 Python 实现。

    from gamesir import c3_protocol, c3_hid
    print(c3_protocol.build_baseinfo_query().hex())
    # 00 20 00 04 24 ...

文件说明：
    c3_protocol.py  纯编解码（帧、电量、灯光、输入报告），无 IO，无依赖
    c3_hid.py       hidapi 传输层（枚举、请求队列、心跳）
"""

from . import c3_protocol, c3_hid  # noqa: F401

__all__ = ["c3_protocol", "c3_hid"]
__version__ = "1.0.0"
