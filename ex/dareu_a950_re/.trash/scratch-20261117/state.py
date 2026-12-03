import hid, time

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

def ask(p, wait=0.35):
    while rx.read(64): pass
    tx.send_feature_report(frame(p))
    out = []
    deadline = time.time() + wait
    while time.time() < deadline:
        x = rx.read(64)
        if x: out.append(bytes(x))
        else: time.sleep(0.002)
    return out

names = {0x01: 'TellDrvStatus', 0x02: 'Mode/online', 0x03: 'Connect', 0x04: 'Battery',
         0x0E: 'Profile', 0x0F: 'Flag', 0x10: 'Handshake', 0x08: 'EEread', 0x09: 'sel'}
print('--- 探测各命令当前是否有应答')
for cmd in (0x03, 0x04, 0x0E, 0x10, 0x08):
    payload = [cmd] if cmd != 0x08 else [0x08, 0, 0, 0xA0, 7]
    r = ask(payload)
    print('  %#04x %-14s -> %s' % (cmd, names.get(cmd, ''), [x.hex(' ') for x in r] or '<none>'))
    time.sleep(0.15)
tx.close(); rx.close()
