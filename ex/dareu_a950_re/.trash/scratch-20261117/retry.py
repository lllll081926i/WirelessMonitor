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

def ask(p, wait=0.3):
    while rx.read(64): pass
    tx.send_feature_report(frame(p))
    out = []
    deadline = time.time() + wait
    while time.time() < deadline:
        x = rx.read(64)
        if x: out.append(bytes(x))
        else: time.sleep(0.002)
    return out

for round in range(1, 7):
    a = ask([0x08, 0, 0, 0xA0, 7])
    b = ask([0x04])
    print('round %d  EE=%s  BAT=%s' % (round,
          [x.hex(' ') for x in a] or '<none>', [x.hex(' ') for x in b] or '<none>'))
    time.sleep(5)
tx.close(); rx.close()
