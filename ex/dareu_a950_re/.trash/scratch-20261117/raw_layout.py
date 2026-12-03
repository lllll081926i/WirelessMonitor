"""只读：打印 EEPROM 读命令的完整原始应答，确定应答布局。"""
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

def ask(payload, wait=0.3, retries=5):
    for _ in range(retries):
        while rx.read(64):
            pass
        tx.send_feature_report(frame(payload))
        deadline = time.time() + wait
        while time.time() < deadline:
            r = rx.read(64)
            if r:
                return bytes(r)
            time.sleep(0.003)
        time.sleep(0.02)
    return None

def show(tag, payload):
    got = ask(payload)
    if got is None:
        print('%-22s <no response>' % tag)
        return
    print('%-22s %s   body=%s' % (tag, got.hex(' '), got[1:].hex(' ')))

print('--- 第 1 轮')
for a, ln in ((0x00, 10), (0x04, 1), (0x0A, 1), (0x2C, 10), (0xA0, 7), (0xAF, 1)):
    show('read %#04x len %d' % (a, ln), [0x08, 0x00, (a >> 8) & 0xFF, a & 0xFF, ln])

time.sleep(0.5)
print('--- 第 2 轮（同样请求）')
for a, ln in ((0x00, 10), (0x04, 1), (0x0A, 1), (0x2C, 10), (0xA0, 7), (0xAF, 1)):
    show('read %#04x len %d' % (a, ln), [0x08, 0x00, (a >> 8) & 0xFF, a & 0xFF, ln])

time.sleep(0.5)
print('--- 第 3 轮（地址+2 对齐测试）')
for a, ln in ((0x00, 10), (0x02, 8), (0x2E, 8), (0xA2, 5)):
    show('read %#04x len %d' % (a, ln), [0x08, 0x00, (a >> 8) & 0xFF, a & 0xFF, ln])
tx.close(); rx.close()
