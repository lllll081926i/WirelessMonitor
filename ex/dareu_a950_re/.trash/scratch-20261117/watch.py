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

def ask(p, wait=0.2):
    while rx.read(64): pass
    tx.send_feature_report(frame(p))
    deadline = time.time() + wait
    while time.time() < deadline:
        x = rx.read(64)
        if x: return bytes(x)
        time.sleep(0.002)
    return None

print('监控 0x03 body[5]/body[6]（鼠标在线标志）与 0x08 是否可用')
for i in range(25):
    c = ask([0x03])
    b = ask([0x04])
    e = ask([0x08, 0, 0, 0xA0, 7])
    print('%2d  0x03=%s  0x04=%s  0x08=%s' % (
        i,
        ('%02x/%02x' % (c[6], c[7])) if c else '<none>',
        ('%d%% chg=%d' % (b[6], b[7])) if b else '<none>',
        e.hex(' ') if e else '<none>'))
    time.sleep(2)
tx.close(); rx.close()
