"""只读验证 3：命令从 FF02(Feature 17B) 下发，应答从 FF01(Input 17B) 读回。"""
import hid, time

def path_of(usage_page, usage):
    for d in hid.enumerate():
        if d.get('vendor_id') == 0x260D and d.get('usage_page') == usage_page and d.get('usage') == usage:
            return d['path']
    return None

p_tx = path_of(0xFF02, 2)
p_rx = path_of(0xFF01, 0)

tx = hid.device(); tx.open_path(p_tx)
rx = hid.device(); rx.open_path(p_rx)
rx.set_nonblocking(True)

def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])

# 清掉之前的残留
while True:
    r = rx.read(64)
    if not r:
        break
    print('stale rx', bytes(r).hex(' '))

for cmd in (0x04, 0x10, 0x0E, 0x03):
    print('\n>>> TX', frame([cmd]).hex(' '))
    tx.send_feature_report(frame([cmd]))
    deadline = time.time() + 0.8
    n = 0
    while time.time() < deadline and n < 4:
        r = rx.read(64)
        if r:
            n += 1
            print('    RX', bytes(r).hex(' '))
        else:
            time.sleep(0.005)
    if not n:
        print('    <no input report>')
tx.close(); rx.close()
