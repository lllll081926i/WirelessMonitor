import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
def once(fn, addr, data, chunk, edx, n=1500000):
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
    h.rx_default={7:[bytes([7,0]+[0]*14)]}
    uc=h.uc; buf=h.m32(0x80); h.wr(buf, bytes(data)+b'\x00'*80)
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<IIII',0x0BADF00D, dev, addr, buf))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,chunk); uc.reg_write(UC_X86_REG_EDX,edx)
    try: uc.emu_start(fn,0x0BADF00D,count=n)
    except Exception: return ['EXC']
    return [b.hex(' ') for b in h.feature_reports]
for addr in (0, 12, 0x60):
    print("449040 addr=%#x ->"%addr, once(0x449040, addr, [1,2,3,4], 0, 1))
    print("449280 addr=%#x ->"%addr, once(0x449280, addr, [1,2,3,4], 0, 1))

