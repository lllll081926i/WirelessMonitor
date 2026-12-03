"""只读：dump EEPROM 0x0000..0x0400，输出 records 视图（全部为 0x08 读命令）。"""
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

def ee(addr, ln, tries=6):
    for _ in range(tries):
        while rx.read(64): pass
        tx.send_feature_report(frame([0x08, 0, (addr >> 8) & 0xFF, addr & 0xFF, ln]))
        deadline = time.time() + 0.3
        while time.time() < deadline:
            x = rx.read(64)
            if not x:
                time.sleep(0.002); continue
            f = bytes(x)
            if len(f) < 17 or f[1] != 0x08: continue
            b = f[1:16]
            if b[1] != 0 or (b[2] << 8 | b[3]) != addr or b[4] != ln: continue
            return b[5:5 + ln]
        time.sleep(0.02)
    return None

buf = bytearray()
for a in range(0, 0x400, 10):
    d = ee(a, 10)
    if d is None:
        print('  fail @ %#06x' % a); d = bytes(10)
    buf += d

open('eeprom_readonly.bin', 'wb').write(bytes(buf))
outs = []
for i in range(0, len(buf), 16):
    row = buf[i:i + 16]
    outs.append('%04x  %-47s  %s' % (i, row.hex(' '), ''.join(chr(c) if 32 <= c < 127 else '.' for c in row)))
print('\n'.join(outs))

# 找疑似 DPI 记录：4 字节组且 b3 == (0x55-b0-b1-b2)&0xFF，且 b2 高半字节==b1&0x0F
print('\n== 疑似 DPI 4 字节记录（b2 高位==b1 低 4 位）')
for i in range(0, len(buf) - 3, 4):
    r0, r1, r2, r3 = buf[i:i + 4]
    if (0x55 - r0 - r1 - r2) & 0xFF == r3 and (r2 & 0x0F) == r0 & 0x0F and (r2 >> 4) == (r1 & 0x0F) and r1:
        print('  %#06x: dpi=%d  bytes=%s' % (i, (r2 >> 4 << 8) | (r1 << 8) | r0, bytes([r0, r1, r2, r3]).hex(' ')))
tx.close(); rx.close()
