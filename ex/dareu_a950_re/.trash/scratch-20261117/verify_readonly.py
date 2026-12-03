"""只读综合验证：caps 分类 -> 电量多次读 -> 灯光结构读 -> 颜色表解码。"""
import ctypes, time
from ctypes import wintypes
import hid

hid_dll = ctypes.WinDLL('hid.dll')
k32 = ctypes.WinDLL('kernel32', use_last_error=True)
k32.CreateFileW.restype = wintypes.HANDLE
k32.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD,
                            wintypes.LPVOID, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]


class CAPS(ctypes.Structure):
    _fields_ = [('Usage', wintypes.USHORT), ('UsagePage', wintypes.USHORT),
                ('InputReportByteLength', wintypes.USHORT),
                ('OutputReportByteLength', wintypes.USHORT),
                ('FeatureReportByteLength', wintypes.USHORT),
                ('Reserved', wintypes.USHORT * 17),
                ('NumberLinkCollectionNodes', wintypes.USHORT),
                ('a', wintypes.USHORT * 11)]


def caps_of(path):
    h = k32.CreateFileW(path, 0, 3, None, 3, 0, None)
    if not h or h == wintypes.HANDLE(-1).value:
        return None
    pp = ctypes.c_void_p()
    if not hid_dll.HidD_GetPreparsedData(wintypes.HANDLE(h), ctypes.byref(pp)):
        k32.CloseHandle(wintypes.HANDLE(h)); return None
    c = CAPS()
    hid_dll.HidP_GetCaps(pp, ctypes.byref(c))
    hid_dll.HidD_FreePreparsedData(pp)
    k32.CloseHandle(wintypes.HANDLE(h))
    return c


tx_path = rx_path = None
for d in hid.enumerate():
    if d.get('vendor_id') != 0x260D:
        continue
    p = d['path'].decode()
    c = caps_of(p)
    if c is None:
        continue
    print('caps up=%04X u=%d in=%d feat=%d %s' % (c.UsagePage, c.Usage,
          c.InputReportByteLength, c.FeatureReportByteLength, p.split('#')[-1][:6]))
    if c.FeatureReportByteLength >= 17 and tx_path is None:
        tx_path = p.encode()
    if c.InputReportByteLength >= 17 and rx_path is None and c.FeatureReportByteLength == 0:
        rx_path = p.encode()

print('\nTX =', tx_path)
print('RX =', rx_path)
tx = hid.device(); tx.open_path(tx_path)
rx = hid.device(); rx.open_path(rx_path)
rx.set_nonblocking(True)


def frame(payload):
    body = bytes(payload)[:15]; body += bytes(15 - len(body))
    f = bytes([0x08]) + body
    return f + bytes([(0x55 - sum(f)) & 0xFF])


def ask(payload, wait=0.25, tries=4):
    cmd = payload[0]
    for _ in range(tries):
        while rx.read(64):
            pass
        tx.send_feature_report(frame(payload))
        deadline = time.time() + wait
        while time.time() < deadline:
            r = rx.read(64)
            if not r:
                time.sleep(0.002); continue
            f = bytes(r)
            if len(f) < 17 or f[1] != cmd:
                continue
            return f
        time.sleep(0.02)
    return None


print('\n== 电量 x10')
for i in range(10):
    f = ask([0x04])
    if f is None:
        print('  #%d <none>' % i); continue
    b = f[1:16]
    ok = (0x55 - sum(f[:16])) & 0xFF == f[16]
    print('  #%d body=%s  len=%d battery=%d charging=%d chk=%s' %
          (i, b.hex(' '), b[4], b[5], b[6], 'ok' if ok else 'BAD'))

print('\n== 灯光相关地址')
for addr, ln in ((0xA0, 7), (0x04, 1), (0x0A, 1), (0xA9, 1), (0xAD, 1),
                 (0xAF, 1), (0xB1, 1), (0xB3, 1)):
    f = ask([0x08, 0x00, 0, addr, ln])
    if f is None:
        print('  %#04x <none>' % addr); continue
    b = f[1:16]
    print('  %#04x status=%d echo=%#06x data=%s' % (addr, b[1], b[2] << 8 | b[3],
          b[5:5 + ln].hex(' ')))

print('\n== 颜色表 0x0C..0x4B (16x4)')
f = ask([0x08, 0x00, 0, 0x0C, 0x40]) if False else None
tbl = bytearray()
for a in range(0x0C, 0x4C, 10):
    n = min(10, 0x4C - a)
    f = ask([0x08, 0x00, 0, a, n])
    if f is None:
        print('  %#04x <none>' % a); break
    tbl += f[6:6 + n]
for i in range(0, len(tbl), 4):
    r, g, b_, c = tbl[i:i + 4]
    print('  zone %2d  RGB(%3d,%3d,%3d)  chk %02x %s' % (i // 4, r, g, b_, c,
          'ok' if (0x55 - r - g - b_) & 0xFF == c else 'BAD'))

print('\n== 0x2C 起 32 字节（8 组）')
tbl = bytearray()
for a in range(0x2C, 0x4C, 10):
    n = min(10, 0x4C - a)
    f = ask([0x08, 0x00, 0, a, n])
    if f is None:
        break
    tbl += f[6:6 + n]
for i in range(0, len(tbl), 4):
    r, g, b_, c = tbl[i:i + 4]
    print('  grp %2d  (%3d,%3d,%3d)  chk %02x %s' % (i // 4, r, g, b_, c,
          'ok' if (0x55 - r - g - b_) & 0xFF == c else 'BAD'))
tx.close(); rx.close()
