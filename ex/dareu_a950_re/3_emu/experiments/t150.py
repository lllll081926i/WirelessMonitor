import sys, os, struct, json; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *

def run(fn, addr, data, chunk=0, n=900000):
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
    uc=h.uc; buf=h.m32(0x40); h.wr(buf, bytes(data)+b'\x00'*40)
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<IIII',0x0BADF00D, dev, addr, buf))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,chunk); uc.reg_write(UC_X86_REG_EDX,len(data))
    try: uc.emu_start(fn,0x0BADF00D,count=n)
    except Exception: return ['EXC@%s'%hex(uc.reg_read(UC_X86_REG_EIP))]
    return [b.hex(' ') for b in h.feature_reports]

out={}
for addr in (0x000000,0x00002C,0x000123,0x001234,0x00ABCD,0x123456):
    out['addr_%06x'%addr]=run(0x448a50, addr, [0xAA,0xBB])
out['long_write']=run(0x448a50, 0x2C, list(range(0x11,0x25)), chunk=10)
out['single_byte']=run(0x448a50, 0xAF, [0x01])
print(json.dumps(out, indent=1))

