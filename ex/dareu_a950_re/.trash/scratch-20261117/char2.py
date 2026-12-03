"""只读：严格匹配回显（cmd/addr/len）后再取数据，验证 EEPROM 读是否线性稳定。"""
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

def rd(addr, ln, tries=8, wait=0.25):
    """严格：只接受 body[1]==0 且 addr/len 回显匹配的应答。"""
    for _ in range(tries):
        while rx.read(64):
            pass
        tx.send_feature_report(frame([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln]))
        deadline = time.time() + wait
        while time.time() < deadline:
            r = rx.read(64)
            if not r:
                time.sleep(0.003)
                continue
            b = bytes(r)[1:]
            if b[0] != 0x08 or b[1] != 0:
                continue
            if b[4] != (addr & 0xFF) or b[5] != ln:
                print('    [skip] echo addr=%#04x len=%d' % (b[4], b[5]))
                continue
            return b[6:6 + ln]
        time.sleep(0.03)
    return None

print('== 0x2C 起 10 字节，重复 3 次')
for i in range(3):
    d = rd(0x2C, 10)
    print('  #%d %s' % (i, d.hex(' ') if d else '<none>'))

print('\n== 0xA2 对齐测试')
for a, ln in ((0xA0, 10), (0xA2, 3), (0xA2, 7), (0xA5, 5)):
    d = rd(a, ln)
    print('  %#04x[%2d] %s' % (a, ln, d.hex(' ') if d else '<none>'))

print('\n== 0x2C..0x3C 单字节')
one = []
for a in range(0x2C, 0x3C):
    d = rd(a, 1)
    one.append(d[0] if d else -1)
print('  ', bytes(x & 0xFF for x in one).hex(' '))
d = rd(0x2C, 10)
print('  一次10:', d.hex(' ') if d else None)
tx.close(); rx.close()
