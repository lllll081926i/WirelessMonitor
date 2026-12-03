"""只读：连续 0x04 之后 0x08 的可用性 + 时序敏感度。"""
import hid, time

def open_pair():
    tx = rx = None
    for d in hid.enumerate():
        if d.get('vendor_id') != 0x260D:
            continue
        s = d['path'].decode()
        if 'Col07' in s and tx is None:
            tx = d['path']
        if 'Col05' in s and rx is None:
            rx = d['path']
    t = hid.device(); t.open_path(tx)
    r = hid.device(); r.open_path(rx); r.set_nonblocking(True)
    return t, r


def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])


def ask(t, r, payload, wait=0.4):
    for _ in range(5):
        while r.read(64):
            pass
        t.send_feature_report(frame(payload))
        deadline = time.time() + wait
        while time.time() < deadline:
            x = r.read(64)
            if x:
                f = bytes(x)
                if f[1] == payload[0]:
                    return f
            else:
                time.sleep(0.002)
        time.sleep(0.02)
    return None

t, r = open_pair()
print('battery x10:')
for i in range(10):
    f = ask(t, r, [0x04])
    print('  #%d %s' % (i, f.hex(' ') if f else '<none>'))

print('\n之后立刻读 0x08：')
for addr in (0xA0, 0x04, 0x2C, 0xAF):
    f = ask(t, r, [0x08, 0, 0, addr, 8])
    print('  %#04x %s' % (addr, f.hex(' ') if f else '<none>'))

print('\n再等 1 秒后读 0x08：')
time.sleep(1.0)
for addr in (0xA0, 0x2C):
    f = ask(t, r, [0x08, 0, 0, addr, 8])
    print('  %#04x %s' % (addr, f.hex(' ') if f else '<none>'))
t.close(); r.close()
