"""只读验证 2：应答走 HID 输入报表（ReadFile），不是 GetFeature。"""
import hid, time

TARGET = for_d = None
for d in hid.enumerate():
    if d.get('vendor_id') == 0x260D and d.get('usage_page') == 0xFF02 and d.get('usage') == 2:
        TARGET = d['path']
dev = hid.device()
dev.open_path(TARGET)
dev.set_nonblocking(True)

def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])

print('send cmd 0x04')
print(' tx', frame([0x04]).hex(' '))
dev.send_feature_report(frame([0x04]))
deadline = time.time() + 1.0
n = 0
while time.time() < deadline and n < 8:
    r = dev.read(64)
    if r:
        n += 1
        print(' rx', bytes(r).hex(' '))
    else:
        time.sleep(0.005)
if n == 0:
    print(' <no input report>')
dev.close()
