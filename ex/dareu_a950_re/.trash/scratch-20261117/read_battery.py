"""只读验证：在正确的厂商集合上发查询命令 0x04，读回电量。不写 EEPROM。"""
import hid, time

TARGET = None
for d in hid.enumerate():
    if d.get('vendor_id') == 0x260D and d.get('usage_page') == 0xFF02 and d.get('usage') == 2:
        TARGET = d
print('target:', TARGET['path'] if TARGET else None)

dev = hid.device()
dev.open_path(TARGET['path'])
dev.set_nonblocking(True)

def frame(payload):
    body = bytes(payload)[:15]
    body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])

for cmd in (0x04, 0x10, 0x0E):
    f = frame([cmd])
    print('\n>>> SetFeature', f.hex(' '))
    n = dev.send_feature_report(f)
    print('    send_feature_report ->', n)
    deadline = time.time() + 0.5
    seen = 0
    while time.time() < deadline:
        got = dev.get_feature_report(0x08, 17)
        if got:
            seen += 1
            print('    GET', bytes(got).hex(' '))
            if seen >= 3:
                break
        time.sleep(0.01)
    if not seen:
        print('    <no response>')

dev.close()
