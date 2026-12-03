"""只读：把 EEPROM 0x00..0x140 全部读出来（只用命令 0x08）。"""
import hid, time, sys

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

def ask(payload, wait=0.6):
    while rx.read(64):
        pass
    tx.send_feature_report(frame(payload))
    deadline = time.time() + wait
    while time.time() < deadline:
        r = rx.read(64)
        if r:
            return bytes(r)
        time.sleep(0.004)
    return None

def rd(addr, ln):
    got = ask([0x08, 0x00, (addr >> 8) & 0xFF, addr & 0xFF, ln])
    if not got:
        return None
    body = got[1:]
    if body[1] != 0:
        return None
    return body[6:6 + ln]

dump = bytearray()
addr = 0
while addr < 0x140:
    chunk = rd(addr, 10)
    if chunk is None:
        print('read fail @ %#04x' % addr)
        chunk = bytes(10)
    dump += chunk
    addr += 10

for i in range(0, len(dump), 16):
    row = dump[i:i + 16]
    print('%04x  %-47s  %s' % (i, row.hex(' '),
          ''.join(chr(c) if 32 <= c < 127 else '.' for c in row)))
open('eeprom_readonly.bin', 'wb').write(dump)
print('\nsaved', len(dump), 'bytes -> eeprom_readonly.bin')
tx.close(); rx.close()
