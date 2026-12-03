#!/usr/bin/env python3
"""
在 sapjoyuniapis DLL 里定位 HID 打开流程与三层协议帧头。

用途：
  1. 确认 DLL 判定目标是 usagePage（只靠 usagePage 过滤）；
  2. 找出 OutputReportByteLength / 帧长；
  3. 找私有帧头常量与指令号，为后续实现「只读」取电量铺路。

用法：
    python tools/dll_hunt.py D:\\111\\resources\\dfu\\sapjoyuniapis_x86_v1.0.16.dll
"""

from __future__ import annotations

import re
import struct
import sys

OBJDUMP = r"D:\Scoop\apps\gcc\current\bin\objdump.exe"
BASE = 0x10000000        # DLL 首选基址，反汇编里的绝对地址以此为准


def pe_sections(path: str):
    data = open(path, "rb").read()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    opt = pe + 24
    opt_size = struct.unpack_from("<H", data, pe + 20)[0]
    sec0 = opt + opt_size
    image_base = struct.unpack_from("<I", data, opt + 28)[0]
    out = []
    for i in range(nsec):
        o = sec0 + i * 40
        name = data[o:o + 8].rstrip(b"\0").decode("latin1")
        vsize, vma, rawsize, rawptr = struct.unpack_from("<IIII", data, o + 8)
        out.append((name, vma, rawsize, rawptr, vsize))
    return data, image_base, out


def read_cstr(data: bytes, off: int, limit: int = 96) -> str:
    end = data.find(b"\0", off, off + limit)
    return data[off:end].decode("latin1", "replace")


def find_string_offsets(data: bytes, needle: str):
    pat = needle.encode("latin1") + b"\0"
    res = []
    i = 0
    while True:
        i = data.find(pat, i)
        if i < 0:
            return res
        res.append(i)
        i += 1


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    path = sys.argv[1]
    data, image_base, sections = pe_sections(path)
    print(f"image_base=0x{image_base:08X}")

    def va_of(off: int) -> int | None:
        for name, vma, rawsize, rawptr, vsize in sections:
            if rawptr <= off < rawptr + rawsize:
                return image_base + vma + (off - rawptr)
        return None

    targets = [
        "The device usage page doesn't match: 0x%x",
        "Openning the hid device failed: %ws, %d",
        "Calling HidP_GetCaps failed due to 0x%x",
        "Calling HidD_GetPreparsedData failed for device: %ws",
        "Calling HidD_GetAttributes failed for device: %ws",
    ]
    for t in targets:
        for off in find_string_offsets(data, t):
            va = va_of(off)
            print(f"[str] 0x{va:08X}  {t}")

    # 找出所有 4 字节小端 65402(0xFF7A) / 65440(0xFFA0) 常量
    for val in (0xFF7A, 0xFFA0, 0xFFFF):
        pat = struct.pack("<I", val)
        hits = [m.start() for m in re.finditer(re.escape(pat), data)]
        vas = [va_of(h) for h in hits]
        vas = [v for v in vas if v]
        print(f"[const] 0x{val:04X} 出现 {len(hits)} 次, 前 10 个 VA: "
              + ", ".join(f"0x{v:08X}" for v in vas[:10]))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
