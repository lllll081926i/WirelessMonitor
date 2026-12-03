"""只读：排查 0x04 查询之后 0x08 读为什么不应答。"""
import hid, time

def open_pair():
    tx = rx = None
    for d in hid.enumerate():
        if d.get('vendor_id') != 0x260D:
            continue
        p = d['path']
        s = p.decode()
        if 'Col07' in s and tx is None:
            tx = p
        if 'Col05' in s and rx is None:
            rx = p
    t = hid.device(); t.open_path(tx)
    r = hid.device(); r.open_path(rx); r.set_nonblocking(True)
    return t, r


def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])


def ask(t, r, payload, wait=0.5):
    while r.read(64):
        pass
    t.send_feature_report(frame(payload))
    deadline = time.time() + wait
    out = []
    while time.time() < deadline:
        x = r.read(64)
        if x:
            out.append(bytes(x))
        else:
            time.sleep(0.002)
    return out


print('--- 场景 A：全新打开，先 0x08')
t, r = open_pair()
print(' read a0 :', [x.hex(' ') for x in ask(t, r, [0x08, 0, 0, 0xA0, 7])])
print(' read 04 :', [x.hex(' ') for x in ask(t, r, [0x08, 0, 0, 0x04, 1])])
print(' battery :', [x.hex(' ') for x in ask(t, r, [0x04])])
print(' read a0 :', [x.hex(' ') for x in ask(t, r, [0x08, 0, 0, 0xA0, 7])])
t.close(); r.close()

time.sleep(0.4)
print('\n--- 场景 B：全新打开，先 0x04 再 0x08')
t, r = open_pair()
print(' battery :', [x.hex(' ') for x in ask(t, r, [0x04])])
time.sleep(0.2)
print(' read a0 :', [x.hex(' ') for x in ask(t, r, [0x08, 0, 0, 0xA0, 7])])
time.sleep(0.2)
print(' read a0 :', [x.hex(' ') for x in ask(t, r, [0x08, 0, 0, 0xA0, 7])])
t.close(); r.close()

time.sleep(0.4)
print('\n--- 场景 C：先 0x10 握手，再 0x08')
t, r = open_pair()
print(' handshake:', [x.hex(' ') for x in ask(t, r, [0x10, 0, 0, 0, 1])])
time.sleep(0.2)
print(' read a0 :', [x.hex(' ') for x in ask(t, r, [0x08, 0, 0, 0xA0, 7])])
t.close(); r.close()
