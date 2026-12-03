"""只读：表征 EEPROM 读语义 + 观察休眠行为。"""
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

def ask(payload, wait=0.4):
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

def rd(addr, ln, tries=3):
    for t in range(tries):
        got = ask([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln])
        if got:
            b = got[1:]
            if b[1] == 0:
                return b[6:6 + ln]
        time.sleep(0.05)
    return None

print('== 稳定性：同一请求重复 3 次')
for i in range(3):
    d = rd(0x2C, 10)
    print('  #%d %s' % (i, d.hex(' ') if d else '<no resp>'))

print('\n== 线性性：0x2C..0x3B 逐字节')
one = []
for a in range(0x2C, 0x3C):
    d = rd(a, 1)
    one.append(d[0] if d else -1)
    print('  %#04x -> %s' % (a, '%02x' % d[0] if d else '<none>'))
print('  单字节拼接:', bytes(x & 0xFF for x in one).hex(' '))
d = rd(0x2C, 10)
print('  一次读 10 :', d.hex(' ') if d else None)

print('\n== 长度/对齐')
for a, ln in ((0x2C, 4), (0x2C, 8), (0x2E, 10), (0x30, 10), (0xA0, 7), (0xA0, 10), (0xA2, 7), (0xA2, 3)):
    d = rd(a, ln)
    print('  %#04x[%2d] %s' % (a, ln, d.hex(' ') if d else '<none>'))
tx.close(); rx.close()
