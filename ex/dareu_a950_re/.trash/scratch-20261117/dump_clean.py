import hid, time, sys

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

def ee(addr, ln, gap=0.08, tries=8):
    for _ in range(tries):
        while rx.read(64):
            pass
        tx.send_feature_report(frame([0x08, 0, (addr >> 8) & 0xFF, addr & 0xFF, ln]))
        deadline = time.time() + 0.25
        got = None
        while time.time() < deadline:
            x = rx.read(64)
            if not x:
                time.sleep(0.002); continue
            f = bytes(x)
            if len(f) < 17 or f[1] != 0x08: continue
            if (0x55 - sum(f[:16])) & 0xFF != f[16]:
                continue
            b = f[1:16]
            if b[1] != 0: continue
            if (b[2] << 8 | b[3]) != addr or b[4] != ln: continue
            got = bytes(b[5:5 + ln])
            break
        if got is not None:
            time.sleep(gap)
            return got
        time.sleep(0.05)
    time.sleep(gap)
    return None

miss = 0
buf = bytearray()
for a in range(0, 0x100, 10):
    d = ee(a, 10)
    if d is None:
        miss += 1
        print('  MISS %#04x' % a); d = bytes([0xEE]*10)
    buf += d

for i in range(0, len(buf), 16):
    row = buf[i:i+16]
    print('%04x  %-47s  %s' % (i, row.hex(' '), ''.join(chr(c) if 32 <= c < 127 else '.' for c in row)))
print('miss', miss)
open('eeprom_readonly.bin','wb').write(bytes(buf))
tx.close(); rx.close()
