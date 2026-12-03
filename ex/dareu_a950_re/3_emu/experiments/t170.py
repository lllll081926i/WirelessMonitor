import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
def once(fn, args, ecx, edx, rx=None, data=None, n=600000):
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
    h.rx_default=rx or {}
    uc=h.uc
    b=h.m32(0x80)
    if data: h.wr(b, bytes(data))
    a=[b if x=='BUF' else (dev if x=='DEV' else x) for x in args]
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<I',0x0BADF00D))
    for i,v in enumerate(a): h.wr(esp+4+4*i, struct.pack('<I', v & 0xffffffff))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,ecx); uc.reg_write(UC_X86_REG_EDX,edx)
    try: uc.emu_start(fn,0x0BADF00D,count=n)
    except Exception: return ['EXC@%s'%hex(uc.reg_read(UC_X86_REG_EIP))], b''
    return [x.hex(' ') for x in h.feature_reports], h.rd(b,16)

# EEPROM read: 448db0(this=ecx, a0=addr, a1=?, a2=len?)
for args,ecx,edx in ((['DEV',0x0123,8],0,0), (['DEV',0x0123],8,0), (['DEV','BUF',0x0123],8,0)):
    f,b = once(0x448db0, args, ecx, edx, rx={8:[bytes([8,0]+list(range(0x20,0x2E)))]})
    print("read args=%s ecx=%s ->"%(args,ecx), f, "buf:", b.hex(' '))

