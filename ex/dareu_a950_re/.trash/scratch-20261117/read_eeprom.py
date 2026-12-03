"""只读验证 4：EEPROM 读命令 0x08（纯读，不写任何配置）。"""
import hid, time

def path_of(up, u):
    for d in hid.enumerate():
        if d.get('vendor_id') == 0x260D and d.get('usage_page') == up and d.get('usage') == u:
            return d['path']

tx = hid.device(); tx.open_path(path_of(0xFF02, 2))
rx = hid.device(); rx.open_path(path_of(0xFF01, 0))
rx.set_nonblocking(True)

def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])

def ask(payload, wait=0.6):
    while rx.read(64):
        pass
    tx.send_feature_report(frame(payload))
    deadline = time.time() + wait
    while time.time() < deadline:
        r = rx.read(64)
        if r:
            return bytes(r)
        time.sleep(0.005)
    return None

for addr, ln in ((0x00, 0x10), (0x04, 1), (0x0A, 1), (0x2C, 0x14), (0xA0, 7), (0xAF, 1), (0x60, 0x10)):
    got = ask([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln])
    print('read addr=%#06x len=%#04x -> %s' % (addr, ln, got.hex(' ') if got else '<none>'))
tx.close(); rx.close()
