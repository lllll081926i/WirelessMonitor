"""真机只读回归：用本机 A950 抓到的真实字节重放，验证解码链路。

纯离线，不连设备。所有数据来自真机（VID 0x260D / PID 0x1074，2.4G 接收器）：
  * 上行应答走 usage_page 0xFF01 的 17 字节 Input Report，report id 0x09
  * 抓取时只用了命令 0x04（电量）、0x03（在线位）、0x08（EEPROM 读）
  * 没有写过任何 EEPROM
原始抓取记录见 ../evidence/readonly-probe.log，EEPROM 快照见
../evidence/eeprom_readonly.bin。
"""
import os
import sys

sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..', 'code'))
import dareu950 as d


def h(s):
    return bytes.fromhex(s.replace(' ', ''))


# --- 真机上行帧（原样抓取） -------------------------------------------------
BATTERY = h('09 04 00 00 00 02 64 00 00 00 00 00 00 00 00 00 e2')
CONNECT_ON = h('09 03 00 00 00 01 01 00 00 00 00 00 00 00 00 00 47')
CONNECT_OFF = h('09 03 00 00 00 01 00 00 00 00 00 00 00 00 00 00 48')
PROFILE = h('09 0e 00 00 00 01 00 00 00 00 00 00 00 00 00 00 3d')
READ_0x2C = h('09 08 00 00 2c 0a ff 00 00 56 00 00 ff 56 00 ff 65')
READ_0x2E = h('09 08 00 00 2e 08 00 56 00 00 ff 56 00 ff 00 00 64')
READ_0xA0 = h('09 08 00 00 a0 07 03 ff 00 ff 96 96 28 00 00 00 48')
READ_0x04 = h('09 08 00 00 04 01 03 00 00 00 00 00 00 00 00 00 3c')

#: 真机 EEPROM 快照 0x0000..0x00BF（一次 0x08 分块读回来的连续数据）
#: 完整 0x0000..0x0100 快照见 ../evidence/eeprom_readonly.bin
EE_HEAD = h('01 54 05 50 03 52 00 55 00 55 01 54 09 09 00 43'
            ' 12 12 00 31 25 25 00 0b 4b 4b 00 bf 96 96 00 29'
            ' 96 96 00 29 96 96 00 29 96 96 00 29 ff 00 00 56'
            ' 00 00 ff 56 00 ff 00 56 ff ff 00 57 ff 00 ff 57'
            ' ff 80 00 d6 ff ff ff 58 ff ff ff 58 02 53 80 d5'
            ' 03 52 00 55 ff 00 ff 57 00 55 80 d5 03 52 00 55'
            ' 01 01 00 53 01 02 00 52 01 04 00 50 01 08 00 4c'
            ' 01 10 00 44 02 01 00 52 04 0a 03 44 08 00 00 4d'
            ' 07 00 00 4e 02 02 00 51 02 03 00 50 00 00 00 55'
            ' 00 00 00 55 00 00 00 55 00 00 00 55 00 00 00 55'
            ' 03 ff 00 ff 96 96 28 00 55 04 51 00 55 03 52 00'
            ' 55 00 55 00 55 ff ff ff ff ff ff ff ff ff ff ff')


def read_frame(addr, blob):
    """按真机格式重封一帧 EEPROM 读应答（数据取自真机快照 EE_HEAD）。"""
    body = bytes([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, len(blob)]) + blob
    body += bytes(15 - len(body))
    frame = bytes([0x09]) + body
    return frame + bytes([d.checksum(frame[:16])])


class FakeLink:
    """假 HID 对：send_feature_report 收到命令后按真机行为回一帧上行应答。

    tx 与 rx 共享同一个实例，模拟“命令走 Feature 通道、应答走 Input 通道”。
    离线（online=False）时固件不应答 0x08 —— 与真机实测一致。
    """

    def __init__(self, online=True):
        self.queue = []
        self.online = online
        self.sent = []

    # rx 侧
    def read(self, n):
        return self.queue.pop(0) if self.queue else []

    def set_nonblocking(self, flag):
        pass

    # tx 侧
    def send_feature_report(self, frame):
        f = bytes(frame)
        assert len(f) == d.REPORT_LEN, len(f)
        assert d.checksum(f[:16]) == f[16], f.hex(' ')
        self.sent.append(f)
        cmd = f[1]
        if cmd == d.CMD_BATTERY:
            self.queue.append(BATTERY)
        elif cmd == d.CMD_CONNECT:
            self.queue.append(CONNECT_ON if self.online else CONNECT_OFF)
        elif cmd == d.CMD_PROFILE:
            self.queue.append(PROFILE)
        elif cmd == d.CMD_EEPROM_READ and self.online:
            addr = (f[3] << 8) | f[4]
            ln = f[5]
            if addr == 0xA0 and ln == 7:
                self.queue.append(READ_0xA0)
            elif addr == 0x04 and ln == 1:
                self.queue.append(READ_0x04)
            elif addr == 0x2C and ln == 10:
                self.queue.append(READ_0x2C)
            elif addr + ln <= len(EE_HEAD):
                self.queue.append(read_frame(addr, EE_HEAD[addr:addr + ln]))
        return d.REPORT_LEN

    def close(self):
        pass


def fake_device(online=True):
    link = FakeLink(online)
    return d.A950(link, link)


def check(name, cond, detail=''):
    print(('PASS' if cond else 'FAIL'), name, detail)
    return 0 if cond else 1


def main():
    bad = 0

    # 1) 上行帧解析：report id 0x09 + 独立校验
    body = d.parse_response(BATTERY)
    bad += check('parse_response(battery)', body is not None and body[0] == 0x04
                 and body[5] == 0x64, body.hex(' ') if body else '<none>')
    # 下行 report id 0x08 的帧不能当成应答（校验式相同，靠 id 区分）
    bad += check('parse_response 拒绝下行 id 0x08',
                 d.parse_response(d.build_frame([0x04])) is None)

    # 2) 电量 + 在线位
    st = fake_device().read_status()
    bad += check('read_status', st is not None and st.battery == 100
                 and st.charging is False and st.online is True, str(st))

    # 3) 在线位两态
    on = fake_device(True).is_online()
    off = fake_device(False).is_online()
    bad += check('is_online', on is True and off is False, '%s / %s' % (on, off))

    # 4) EEPROM 分块读：0x00 起 20 字节要拆成 10+10
    data = fake_device().read_eeprom(0x00, 20)
    bad += check('read_eeprom 分块', data is not None and len(data) == 20
                 and data == EE_HEAD[:20], data.hex(' ') if data else '<none>')

    # 5) EEPROM 线性性：0x2C 起 10 字节的后 8 字节 == 0x2E 起 8 字节
    a = fake_device().read_eeprom(0x2C, 10)
    b = d.parse_response(READ_0x2E)
    bad += check('EEPROM 地址线性', a is not None and b is not None
                 and a[2:10] == b[5:13],
                 '%s vs %s' % (a[2:10].hex(' ') if a else None,
                               b[5:13].hex(' ') if b else None))

    # 6) 长度上限：11 字节请求被拆成 10 + 1，绝不发非法单帧
    frames = d.make_eeprom_read(0x00, 11)
    lens = [frames[i + 5] for i in range(0, len(frames), d.REPORT_LEN)]
    bad += check('make_eeprom_read 拆包', lens == [10, 1], str(lens))

    # 7) 设备离线时 read_eeprom 必须返回 None（真机：0x08 无应答）
    bad += check('离线时 read_eeprom 返回 None',
                 fake_device(False).read_eeprom(0xA0, 7) is None)

    # 8) 灯光主控块解码（真机 0xA0 = 03 ff 00 ff 96 96 28 → UI4 霓虹 品红）
    blk = d.decode_led_mode_block(h('03 ff 00 ff 96 96 28'))
    bad += check('decode_led_mode_block', blk['checksum_ok'] and blk['ui_mode'] == 4
                 and blk['mode_name'] == '霓虹' and blk['rgb'] == (255, 0, 255)
                 and blk['aux1'] == 150 and blk['aux2'] == 150, str(blk))

    # 9) 8 分区色表解码（真机 0x2C..0x4B，8 组校验位全过）
    tbl = d.decode_led_table(h('ff 00 00 56  00 00 ff 56  00 ff 00 56  ff ff 00 57'
                               ' ff 00 ff 57  ff 80 00 d6  ff ff ff 58  ff ff ff 58'))
    bad += check('decode_led_table', tbl == [(255, 0, 0), (0, 0, 255), (0, 255, 0),
                                             (255, 255, 0), (255, 0, 255),
                                             (255, 128, 0), (255, 255, 255),
                                             (255, 255, 255)], str(tbl))

    # 10) 编码/解码互逆
    colors = [(255, 0, 0), (0, 128, 255), (17, 34, 51)]
    bad += check('led table 往返',
                 d.decode_led_table(d.encode_led_table(colors)) == colors)

    # 11) 只读会话必须拒绝写入
    try:
        fake_device().set_led(1, 8, 5, (255, 0, 0))
        bad += check('只读会话拒绝写入', False)
    except PermissionError:
        bad += check('只读会话拒绝写入', True)

    # 12) read_lighting 端到端（真机快照）
    light = fake_device().read_lighting(zones=True)
    ok = (light.mode is not None and light.mode['ui_mode'] == 4
          and light.brightness_step == 3 and light.zones8 is not None
          and light.zones8[0] == (255, 0, 0))
    bad += check('read_lighting 端到端', ok,
                 'bright=%s zones=%s' % (light.brightness_step,
                                         light.zones8[0] if light.zones8 else None))

    # 13) 离线时 read_lighting 不浪费时间，直接返回 offline 提示
    off = fake_device(False).read_lighting()
    bad += check('离线时 read_lighting 短路', off.offline and off.mode is None
                 and '不在线' in off.describe(), repr(off.describe()[:20]))

    print('\n失败项:', bad)
    return 1 if bad else 0


if __name__ == '__main__':
    sys.exit(main())

