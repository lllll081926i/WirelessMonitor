"""只读：修正应答切片（data = payload[5:5+len]），dump EEPROM 0x00..0x140。"""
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

def rd(addr, ln, tries=6, wait=0.3):
    for _ in range(tries):
        while rx.read(64):
            pass
        tx.send_feature_report(frame([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln]))
        deadline = time.time() + wait
        while time.time() < deadline:
            r = rx.read(64)
            if not r:
                time.sleep(0.003); continue
            f = bytes(r)
            if len(f) < 17 or f[0] != 0x09:
                continue
            p = f[1:16]                     # 15 字节 payload，f[16] 是校验
            if p[0] != 0x08 or p[1] != 0:
                continue
            if (p[2] << 8 | p[3]) != addr or p[4] != ln:
                continue
            return p[5:5 + ln]
        time.sleep(0.02)
    return None

buf = bytearray()
for addr in range(0, 0x140, 10):
    d = rd(addr, 10)
    if d is None:
        print('fail @ %#04x' % addr); d = bytes(10)
    buf += d

for i in range(0, len(buf), 16):
    row = buf[i:i + 16]
    print('%04x  %-47s  %s' % (i, row.hex(' '), ''.join(chr(c) if 32 <= c < 127 else '.' for c in row)))
open('eeprom_readonly.bin', 'wb').write(bytes(buf))
print('\nsaved', len(buf))
tx.close(); rx.close()
