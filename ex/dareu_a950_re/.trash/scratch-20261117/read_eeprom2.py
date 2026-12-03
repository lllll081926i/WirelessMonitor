"""只读探测：EEPROM 分块上限、灯光/DPI 各区实际内容。全程只用命令 0x08（读）。"""
import hid, time

def path_of(up, u):
    for d in hid.enumerate():
        if d.get('vendor_id') == 0x260D and d.get('usage_page') == up and d.get('usage') == u:
            return d['path']

tx = hid.device(); tx.open_path(path_of(0xFF02, 2))
rx = hid.device(); rx.open_path(path_of(0xFF01, 0))
rx.set_nonblocking(True)

def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])

def ask(payload, wait=0.6):
    while rx.read(64):
        pass
    tx.send_feature_report(frame(payload))
    deadline = time.time() + wait
    while time.time() < deadline:
        r = rx.read(64)
        if r:
            return bytes(r)
        time.sleep(0.004)
    return None

def rd(addr, ln):
    got = ask([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln])
    if not got:
        return None, None
    body = got[1:]
    return body[1], body[6:6 + ln]   # status, data

print('== 分块上限测试')
for ln in (9, 10, 11, 12, 16):
    st, data = rd(0x00, ln)
    print('  len=%2d status=%s data=%s' % (ln, st, data.hex(' ') if data else None))

print('\n== 关键地址（逐字节/小分块）')
for addr, ln in ((0x00, 1), (0x04, 1), (0x0A, 1), (0x2C, 8), (0x30, 8),
                 (0x60, 8), (0x68, 8), (0x70, 8), (0xA0, 7), (0xA9, 1),
                 (0xAD, 1), (0xAF, 1), (0xB1, 1), (0xB3, 1), (0x46, 1)):
    st, data = rd(addr, ln)
    print('  %#06x[%2d] status=%s  %s' % (addr, ln, st, data.hex(' ') if data else None))

print('\n== 0x00..0x60 逐 10 字节地图（找 DPI 表真实位置）')
for addr in range(0x00, 0x60, 10):
    st, data = rd(addr, 10)
    print('  %#04x status=%s  %s' % (addr, st, data.hex(' ') if data else None))
tx.close(); rx.close()
