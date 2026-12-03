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

def ask(p, wait=0.25):
    while rx.read(64): pass
    tx.send_feature_report(frame(p))
    out = []
    deadline = time.time() + wait
    while time.time() < deadline:
        x = rx.read(64)
        if x: out.append(bytes(x))
        else: time.sleep(0.002)
    return out

def ee():
    r = ask([0x08, 0, 0, 0xA0, 7])
    return r[0].hex(' ') if r else '<none>'

print('0x08 x30 @100ms:')
for i in range(30):
    print('  %2d %s' % (i, ee()))
    time.sleep(0.1)

print('\n先 0x03 (Connect) 再 0x08 x5:')
for i in range(5):
    ask([0x03]); time.sleep(0.05); print('  %d %s' % (i, ee())); time.sleep(0.2)

print('\n先 0x09 (select, bData=1) 再 0x08 x5:')
for i in range(5):
    ask([0x09, 0x00, 0x00, 0x00, 0x01]); time.sleep(0.05); print('  %d %s' % (i, ee())); time.sleep(0.2)

print('\n先 0x0E 再 0x08 x3:')
for i in range(3):
    ask([0x0E]); time.sleep(0.05); print('  %d %s' % (i, ee())); time.sleep(0.2)
tx.close(); rx.close()
