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

def ask(p, wait=3.0):
    while rx.read(64): pass
    tx.send_feature_report(frame(p))
    deadline = time.time() + wait
    out = []
    while time.time() < deadline:
        x = rx.read(64)
        if x:
            out.append(bytes(x))
            print('   rx @%.2fs %s' % (wait - (deadline - time.time()), bytes(x).hex(' ')))
        else:
            time.sleep(0.002)
    return out

print('0x08 0xA0 等 3 秒:')
ask([0x08, 0, 0, 0xA0, 7])
print('0x10 等 3 秒:')
ask([0x10, 0, 0, 0, 1])
tx.close(); rx.close()
