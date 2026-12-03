"""只读：用 HidD_GetPreparsedData / HidP_GetCaps 列出每个集合的报表能力。"""
import ctypes
from ctypes import wintypes
import hid

hid_dll = ctypes.WinDLL('hid.dll')
setup = ctypes.WinDLL('setupapi.dll')
k32 = ctypes.WinDLL('kernel32', use_last_error=True)

GENERIC_READ = 0x80000000
GENERIC_WRITE = 0x40000000
FILE_SHARE_READ = 1
FILE_SHARE_WRITE = 2
OPEN_EXISTING = 3

k32.CreateFileW.restype = wintypes.HANDLE
k32.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD,
                            wintypes.LPVOID, wintypes.DWORD, wintypes.DWORD,
                            wintypes.HANDLE]


class HIDP_CAPS(ctypes.Structure):
    _fields_ = [('Usage', wintypes.USHORT), ('UsagePage', wintypes.USHORT),
                ('InputReportByteLength', wintypes.USHORT),
                ('OutputReportByteLength', wintypes.USHORT),
                ('FeatureReportByteLength', wintypes.USHORT),
                ('Reserved', wintypes.USHORT * 17),
                ('NumberLinkCollectionNodes', wintypes.USHORT),
                ('NumberInputButtonCaps', wintypes.USHORT),
                ('NumberInputValueCaps', wintypes.USHORT),
                ('NumberInputDataIndices', wintypes.USHORT),
                ('NumberOutputButtonCaps', wintypes.USHORT),
                ('NumberOutputValueCaps', wintypes.USHORT),
                ('NumberOutputDataIndices', wintypes.USHORT),
                ('NumberFeatureButtonCaps', wintypes.USHORT),
                ('k1', wintypes.USHORT),
                ('NumberFeatureDataIndices', wintypes.USHORT)]


for d in hid.enumerate():
    if d.get('vendor_id') != 0x260D:
        continue
    path = d['path'].decode('utf-8')
    h = k32.CreateFileW(path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None,
                        OPEN_EXISTING, 0, None)
    if h == wintypes.HANDLE(-1).value or not h:
        print('open fail', path, ctypes.get_last_error())
        continue
    pp = ctypes.c_void_p()
    ok = hid_dll.HidD_GetPreparsedData(wintypes.HANDLE(h), ctypes.byref(pp))
    if not ok:
        print('preparsed fail', path)
        k32.CloseHandle(wintypes.HANDLE(h))
        continue
    caps = HIDP_CAPS()
    hid_dll.HidP_GetCaps(pp, ctypes.byref(caps))
    hid_dll.HidD_FreePreparsedData(pp)
    k32.CloseHandle(wintypes.HANDLE(h))
    tag = path.split('#')[-1].split('{')[0]
    print('%-24s up=%04X u=%-3d  in=%-3d out=%-3d feat=%-3d  nodes=%d inBtn=%d inVal=%d featBtn=%d featVal=%d'
          % (tag, caps.UsagePage, caps.Usage,
             caps.InputReportByteLength, caps.OutputReportByteLength,
             caps.FeatureReportByteLength, caps.NumberLinkCollectionNodes,
             caps.NumberInputButtonCaps, caps.NumberInputValueCaps,
             caps.NumberFeatureButtonCaps, caps.NumberFeatureDataIndices))
