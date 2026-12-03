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

print('before:', [x.hex(' ') for x in ask([0x08, 0, 0, 0xA0, 7])] or '<none>')
print('notify 0x02 (client online):', [x.hex(' ') for x in ask([0x02, 0x00, 0x00, 0x00, 0x01])] or '<none>')
time.sleep(0.2)
print('after :', [x.hex(' ') for x in ask([0x08, 0, 0, 0xA0, 7])] or '<none>')
time.sleep(0.2)
print('0x10  :', [x.hex(' ') for x in ask([0x10, 0x00, 0x00, 0x00, 0x01])] or '<none>')
tx.close(); rx.close()
