import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
def run(fn, args, ecx, edx, bufdata=None, n=1500000):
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
    h.rx_default={8:[bytes([8,0]+list(range(0x20,0x2E)))]}
    uc=h.uc
    buf=h.m32(0x80)
    if bufdata: h.wr(buf, bytes(bufdata))
    a=[buf if x=='BUF' else (dev if x=='DEV' else x) for x in args]
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<I',0x0BADF00D))
    for i,v in enumerate(a): h.wr(esp+4+4*i, struct.pack('<I', v & 0xffffffff))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,ecx); uc.reg_write(UC_X86_REG_EDX,edx)
    try: uc.emu_start(fn,0x0BADF00D,count=n)
    except Exception: return ['EXC']
    return [b.hex(' ') for b in h.feature_reports]
print("ReadEE(ecx=len? edx=?) :", run(0x448e0a, ['DEV',0x0123,'BUF'], 8, 8))
print("ReadEE alt             :", run(0x448e0a, [0x0123,'BUF'], 8, 8))

