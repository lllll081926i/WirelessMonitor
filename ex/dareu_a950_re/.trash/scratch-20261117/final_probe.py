"""只读：最终确认应答布局与 EEPROM 线性性（严格校验帧校验和 + 回显）。"""
import hid, time

def open_pair():
    tx = rx = None
    for d in hid.enumerate():
        if d.get('vendor_id') != 0x260D:
            continue
        s = d['path'].decode()
        if 'Col07' in s and tx is None:
            tx = d['path']
        if 'Col05' in s and rx is None:
            rx = d['path']
    t = hid.device(); t.open_path(tx)
    r = hid.device(); r.open_path(rx); r.set_nonblocking(True)
    return t, r

def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])

def ask(t, r, payload, wait=0.35, tries=6):
    for _ in range(tries):
        while r.read(64): pass
        t.send_feature_report(frame(payload))
        deadline = time.time() + wait
        while time.time() < deadline:
            x = r.read(64)
            if not x:
                time.sleep(0.002); continue
            f = bytes(x)
            if len(f) < 17: continue
            if (0x55 - sum(f[:16])) & 0xFF != f[16]:
                print('   [!] bad chk', f.hex(' ')); continue
            body = f[1:16]
            if body[0] != payload[0]: continue
            return body
        time.sleep(0.02)
    return None

def ee(t, r, addr, ln):
    b = ask(t, r, [0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln])
    if b is None or b[1] != 0:
        return None
    if (b[2] << 8 | b[3]) != addr or b[4] != ln:
        print('   echo %#06x/%d != %#06x/%d' % (b[2] << 8 | b[3], b[4], addr, ln))
        return None
    return b[5:5 + ln]

t, r = open_pair()
print('== 应答布局确认')
b = ask(t, r, [0x04])
print('  battery  body=%s  cmd=%#x status=%d len=%d data=%s'
      % (b.hex(' '), b[0], b[1], b[4], b[5:5 + b[4]].hex(' ')))
b = ask(t, r, [0x10, 0, 0, 0, 1])
print('  handshake body=%s' % b.hex(' '))
b = ee(t, r, 0xA0, 7)
print('  0xA0      data=%s' % (b.hex(' ') if b else None))

print('\n== 单字节 vs 分块一致性（同一地址两种读法）')
for addr in (0x04, 0x0A, 0x2C, 0x46, 0xA0, 0xA9, 0xAD, 0xAF, 0xB1, 0xB3):
    singles = [ee(t, r, addr, 1) for _ in range(3)]
    chunk = ee(t, r, addr - (addr % 10) if addr % 10 == 0 else addr, 10)
    print('  %#04x  singles=%s' % (addr, [s.hex() if s else None for s in singles]))

print('\n== 全量 dump 0x00..0x100')
buf = bytearray()
for a in range(0, 0x100, 10):
    d = ee(t, r, a, 10)
    if d is None:
        print('  fail @ %#04x' % a); d = bytes(10)
    buf += d
for i in range(0, len(buf), 16):
    row = buf[i:i + 16]
    print('%04x  %s' % (i, row.hex(' ')))
open('eeprom_readonly.bin', 'wb').write(bytes(buf))
t.close(); r.close()
