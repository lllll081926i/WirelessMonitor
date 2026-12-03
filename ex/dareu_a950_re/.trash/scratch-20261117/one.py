import hid, time, sys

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

def ask(p, wait=0.5):
    while rx.read(64): pass
    tx.send_feature_report(frame(p))
    deadline = time.time() + wait
    while time.time() < deadline:
        x = rx.read(64)
        if x: return bytes(x)
        time.sleep(0.002)
    return None

for addr in (0xA0, 0x2C, 0x04):
    r = ask([0x08, 0, 0, addr, 8])
    print('%#04x -> %s' % (addr, r.hex(' ') if r else '<none>'))
tx.close(); rx.close()
