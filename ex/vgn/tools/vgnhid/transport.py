"""HID 传输层：枚举 / 打开 / 收发（Linux hidraw 与 Windows 通用，基于 hidapi）。

说明：客户端本身用 WebHID（navigator.hid）收发：
  - 写：device.sendReport(reportId, payload)   -> Windows 下等价 HidD_SetOutputReport
  - 读：device.oninputreport                    -> 设备主动上报
  - 特征读：device.sendFeatureReport + receiveFeatureReport
Linux 侧 hidapi 自动选择 hidraw，语义一致。
"""
import hid
from . import devices


def list_devices():
    """返回所有匹配 VGN 设备表的 hidapi 设备（含路径、usage 等）。

    必须同时匹配 vid/pid 与 usagePage/usage：同一个 dongle 会暴露 5~7 个
    collection（键盘、鼠标、消费者控制、厂商自定义页），只按 vid/pid 筛会
    返回一堆无法收发厂商命令的集合，read 直接抛 OSError。
    """
    out = []
    seen = set()
    for info in hid.enumerate():
        for d in devices.DEVICES:
            if (info['vendor_id'] != d['vid'] or info['product_id'] != d['pid']
                    or info['usage_page'] != d['usage_page']
                    or info['usage'] != d['usage']):
                continue
            if info['path'] in seen:
                break
            seen.add(info['path'])
            rec = dict(info)
            rec['vgn'] = d
            out.append(rec)
            break
    return out


class HidChannel:
    def __init__(self, path, report_id):
        self.path = path
        self.report_id = report_id
        self.dev = hid.device()
        self.dev.open_path(path)
        self.dev.set_nonblocking(0)

    def close(self):
        try:
            self.dev.close()
        except Exception:
            pass

    # ---- output report ----
    def send_report(self, payload, report_id=None):
        rid = self.report_id if report_id is None else report_id
        buf = bytes([rid]) + bytes(payload)
        return self.dev.write(buf)

    def send_feature(self, payload, report_id=None):
        rid = self.report_id if report_id is None else report_id
        buf = bytes([rid]) + bytes(payload)
        return self.dev.send_feature_report(buf)

    def get_feature(self, length=64, report_id=None):
        rid = self.report_id if report_id is None else report_id
        return bytes(self.dev.get_feature_report(rid, length))

    def read(self, length=64, timeout_ms=1000):
        """读一帧输入报告；超时或设备被独占时返回空 bytes（read error 不抛异常）。"""
        self.dev.set_nonblocking(0)
        try:
            return bytes(self.dev.read(length, timeout_ms))
        except OSError:
            return b''

    def drain(self):
        """丢弃积压的输入报告。部分 collection 不支持非阻塞读，会抛 read error。"""
        self.dev.set_nonblocking(1)
        got = []
        try:
            while True:
                d = self.dev.read(64)
                if not d:
                    break
                got.append(bytes(d))
        except OSError:
            pass
        finally:
            self.dev.set_nonblocking(0)
        return got
