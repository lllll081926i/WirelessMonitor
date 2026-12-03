"""只读：按正确应答布局（body[5:] 起为数据）dump EEPROM。"""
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

def ask(payload, wait=0.4):
    while rx.read(64):
        pass
    tx.send_feature_report(frame(payload))
    deadline = time.time() + wait
    while time.time() < deadline:
        r = rx.read(64)
        if r:
            return bytes(r)
        time.sleep(0.003)
    return None

def rd(addr, ln, tries=6):
    for _ in range(tries):
        got = ask([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln])
        if not got:
            time.sleep(0.02); continue
        b = got[1:]
        if b[0] != 0x08:
            continue
        if b[1] != 0:               # 状态非 0 = 失败
            return ('ERR%d' % b[1], None)
        if (b[2] << 8 | b[3]) != addr or b[4] != ln:
            print('   echo mismatch addr=%#06x len=%d' % (b[2] << 8 | b[3], b[4]))
            continue
        return (0, b[5:5 + ln])
    return (None, None)

buf = bytearray()
for addr in range(0, 0x140, 10):
    st, d = rd(addr, 10)
    if d is None:
        print('fail @ %#04x -> %s' % (addr, st))
        d = bytes(10)
    buf += d

for i in range(0, len(buf), 16):
    row = buf[i:i + 16]
    print('%04x  %-47s  %s' % (i, row.hex(' '), ''.join(chr(c) if 32 <= c < 127 else '.' for c in row)))

open('eeprom_readonly.bin', 'wb').write(bytes(buf))
print('\nsaved', len(buf))
tx.close(); rx.close()
