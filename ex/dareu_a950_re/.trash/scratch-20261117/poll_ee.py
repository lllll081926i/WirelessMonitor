"""只读：循环 0x08 探测，观察 EEPROM 读何时可用（不写任何东西）。"""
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
    deadline = time.time() + wait
    while time.time() < deadline:
        x = rx.read(64)
        if x: return bytes(x)
        time.sleep(0.002)
    return None

t0 = time.time()
for i in range(60):
    r = ask([0x08, 0, 0, 0xA0, 7])
    print('%5.1fs %s' % (time.time() - t0, r.hex(' ') if r else '<none>'))
    if r:
        break
    time.sleep(1)
tx.close(); rx.close()
