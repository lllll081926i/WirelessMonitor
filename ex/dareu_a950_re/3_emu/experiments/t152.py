import sys, os, struct, json; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
def run(fn, addr, data, chunk=0, n=1500000, this='DEV', edx=None):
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
    uc=h.uc; buf=h.m32(0x80); h.wr(buf, bytes(data)+b'\x00'*80)
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<IIII',0x0BADF00D, dev, addr, buf))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,chunk)
    uc.reg_write(UC_X86_REG_EDX, len(data) if edx is None else edx)
    try: uc.emu_start(fn,0x0BADF00D,count=n)
    except Exception: return ['EXC']
    return [b.hex(' ') for b in h.feature_reports]
def summarize(frames):
    total=0; addrs=[]
    for f in frames:
        b=bytes.fromhex(f)
        addrs.append(((b[2]<<8)|b[3]))
        total+=b[5]
    return dict(n=len(frames), bytes=total, addr_first=hex(addrs[0]) if addrs else None,
                addr_last=hex(addrs[-1]) if addrs else None)
data44=[0x10]*(44)
print("LED8 mask=ff chunk=10:", summarize(run(0x448f20, 0, data44, chunk=10)))
print("LED16 mask=ff chunk=10:", summarize(run(0x449280, 0, [0x20]*96, chunk=10)))
print("DPI  count=5  chunk=10:", summarize(run(0x449040, 0, [0x30]*20, chunk=10, edx=5)))

