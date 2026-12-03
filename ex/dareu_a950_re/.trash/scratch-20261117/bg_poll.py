"""后台只读探测：轮询 0x03 在线位，一旦鼠标醒来说明 EEPROM 读是否恢复。"""
import hid, time, sys

LOG = open('_poll.log', 'w', encoding='utf-8')
def log(*a):
    s = ' '.join(str(x) for x in a)
    print(s); LOG.write(s + '\n'); LOG.flush()

def find(up, u):
    for d in hid.enumerate():
        if d.get('vendor_id') == 0x260D and d.get('usage_page') == up and d.get('usage') == u:
            return d['path']

tx = hid.device(); tx.open_path(find(0xFF02, 2))
rx = hid.device(); rx.open_path(find(0xFF01, 0))
rx.set_nonblocking(True)

def frame(p):
    b = bytes(p)[:15]; b += bytes(15 - len(b))
    f = bytes([0x08]) + b
    return f + bytes([(0x55 - sum(f)) & 0xFF])

def ask(p, wait=0.2):
    for _ in range(3):
        while rx.read(64): pass
        tx.send_feature_report(frame(p))
        deadline = time.time() + wait
        while time.time() < deadline:
            x = rx.read(64)
            if not x:
                time.sleep(0.002); continue
            f = bytes(x)
            if len(f) < 17 or (0x55 - sum(f[:16])) & 0xFF != f[16]:
                continue
            return f[1:16]
        time.sleep(0.02)
    return None

t0 = time.time()
awake = False
while time.time() - t0 < 120:
    c = ask([0x03])
    online = c[5] if c else None
    b = ask([0x04])
    e = ask([0x08, 0, 0, 0xA0, 7])
    log('%5.1fs online=%s battery=%s ee=%s' % (time.time() - t0, online,
        ('%d chg=%d' % (b[5], b[6])) if b else '<none>',
        e[5:].hex(' ') if e else '<none>'))
    if e:
        log('EEPROM 读恢复，dump 关键地址：')
        for addr, ln in ((0xA0, 7), (0x04, 1), (0x0A, 1), (0x2C, 32), (0x60, 40),
                         (0xAF, 1), (0xB1, 1), (0xA9, 1), (0xB3, 1), (0xAD, 1)):
            r = ask([0x08, 0, 0, addr, 10]) if ln > 10 else ask([0x08, 0, 0, addr, ln])
            log('  %#04x[%d] -> %s' % (addr, ln, r[5:].hex(' ') if r else '<none>'))
        break
    time.sleep(1.0)
log('done')
tx.close(); rx.close(); LOG.close()
