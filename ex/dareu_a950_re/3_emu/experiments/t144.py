import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
def once(fn, args, ecx, edx, data=None, n=900000):
    h=harness.Harness(); dev=h.make_dev(); h.wr32(0x5eeddc,1)
    h.hooks.pop(0x4485a0, None)
    rh=h.handle_api
    def patched(dll,f):
        if f=='HidD_SetFeature':
            uc=h.uc; esp=uc.reg_read(UC_X86_REG_ESP)
            h.feature_reports.append(bytes(uc.mem_read(h.rd32(esp+8), h.rd32(esp+12))))
            h.std_ret(1,12); return
        return rh(dll,f)
    h.handle_api=patched
    h.rx_default={7:[bytes([7,0]+[0]*14)], 8:[bytes([8,0]+list(range(1,15)))]}
    uc=h.uc; buf=None
    if data is not None:
        buf=h.m32(0x40); h.wr(buf, bytes(data)+b'\x00'*40)
    a=[buf if x=='BUF' else (dev if x=='DEV' else x) for x in args]
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<I',0x0BADF00D))
    for i,v in enumerate(a): h.wr(esp+4+4*i, struct.pack('<I', v & 0xffffffff))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,ecx)
    uc.reg_write(UC_X86_REG_EDX, buf if edx=='BUF' else edx)
    try: uc.emu_start(fn,0x0BADF00D,count=n)
    except Exception: return 'EXC@%s'%hex(uc.reg_read(UC_X86_REG_EIP))
    return [b.hex(' ') for b in h.feature_reports]
# 0x448f20(ecx=zone mask, edx=src buffer, args=(this, base_addr))
print("LED 2 zones, mask=0x03, args=(DEV,BUF):",
      once(0x448f20, ['DEV','BUF'], 0x03, 'BUF', data=[0xFF,0x20,0x10,0x26, 0x00,0x30,0x40,0xE5]))
print("LED 1 zone, args=(DEV,0x2C):",
      once(0x448f20, ['DEV',0x2C], 0x01, 'BUF', data=[0xFF,0x20,0x10,0x26]))
print("LED all, args=(DEV,0):",
      once(0x448f20, ['DEV',0], 0xFF, 'BUF', data=[0x11,0x22,0x33,0x00]*8))

