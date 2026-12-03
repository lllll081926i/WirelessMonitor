"""真机只读验证：电量 + 灯光，全部只用命令 0x03 / 0x04 / 0x08。

不写任何 EEPROM。输出写入 evidence/readonly-probe.log。
"""
import os
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, 'code'))
import dareu950 as d

LOG_PATH = os.path.join(ROOT, 'evidence', 'readonly-probe.log')
lines = []


def log(s=''):
    lines.append(s)
    print(s)
    with open(LOG_PATH, 'w', encoding='utf-8') as f:
        f.write('\n'.join(lines) + '\n')


def main():
    log('A950 真机只读验证  %s' % time.strftime('%Y-%m-%d %H:%M:%S'))
    log('本脚本只用命令 0x03（在线位）、0x04（电量）、0x08（EEPROM 读），不写任何配置。')
    log()

    log('== HID 集合枚举')
    infos = [i for i in d.A950._enumerate() if i.get('product_id') in d.PID_ORDER]
    for i in infos:
        p = i['path']
        if isinstance(p, bytes):
            p = p.decode('utf-8', 'replace')
        tag = p.split('#')[-1].split('{')[0]
        mark = {d.USAGE_PAGE_CMD: '  <- 命令下行', d.USAGE_PAGE_RESP: '  <- 应答上行'}.get(
            i.get('usage_page'), '')
        log('  PID %04X  usage_page %#06x  usage %-3d  %s%s'
            % (i['product_id'], i.get('usage_page', 0), i.get('usage', -1), tag, mark))
    log()

    dev = d.A950.open()
    log('== 已连接：%s（%s）' % (dev.transport, '可写' if dev.allow_write else '只读'))
    log()

    log('== 电量（命令 0x04）x10')
    for i in range(10):
        st = dev.read_status()
        if st is None:
            log('  #%d <无应答>' % i)
            continue
        log('  #%d body=%s  battery=%d%% charging=%d online=%s'
            % (i, st.raw.hex(' '), st.battery, int(st.charging), st.online))
    log()

    log('== 在线位（命令 0x03）：%s' % dev.is_online())
    log()

    log('== EEPROM 单包长度上限（命令 0x08）')
    for ln in (9, 10, 11, 12, 16):
        body = dev.transact(bytes([d.CMD_EEPROM_READ, 0, 0, 0x00, ln]))
        log('  len=%-2d status=%s data=%s'
            % (ln, body[1] if body else '<无应答>',
               bytes(body[5:5 + ln]).hex(' ') if body and body[1] == 0 else ''))
    log()

    log('== 关键地址只读快照')
    for addr, ln in ((0x04, 1), (0x0A, 1), (0x2C, 32), (0x60, 48),
                     (0xA0, 7), (0xA9, 1), (0xAD, 1), (0xAF, 1),
                     (0xB1, 1), (0xB3, 1)):
        data = dev.read_eeprom(addr, ln)
        log('  %#06x[%2d] %s' % (addr, ln, data.hex(' ') if data else '<读失败>'))
    log()

    log('== FFFF 区（0xC0 起，确认未用）')
    data = dev.read_eeprom(0xC0, 32)
    log('  %s' % (data.hex(' ') if data else '<读失败>'))
    log()

    log('== 灯光现状（read_lighting）')
    light = dev.read_lighting(zones=True)
    log(light.describe())
    log()
    log('== 原始字节')
    for k, v in light.raw.items():
        if isinstance(v, (bytes, bytearray)):
            log('  %-10s %s' % (k, bytes(v).hex(' ')))
    log()

    log('== 完整 EEPROM 快照 0x0000..0x0100')
    full = dev.read_eeprom(0, 0x100)
    if full:
        with open(os.path.join(ROOT, 'evidence', 'eeprom_readonly.bin'), 'wb') as f:
            f.write(full)
        for i in range(0, len(full), 16):
            row = full[i:i + 16]
            log('%04x  %-47s  %s' % (i, row.hex(' '),
                ''.join(chr(c) if 32 <= c < 127 else '.' for c in row)))
    else:
        log('<读失败>')
    dev.close()
    log()
    log('完成。全过程未写入任何 EEPROM。')
    return 0


if __name__ == '__main__':
    sys.exit(main())
