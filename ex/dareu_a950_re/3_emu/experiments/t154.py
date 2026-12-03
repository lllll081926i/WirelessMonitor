import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
from unicorn import UC_HOOK_CODE
def run(fn, args, ecx, edx, n=400000):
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
    uc=h.uc; buf=h.m32(0x80)
    a=[buf if x=='BUF' else (dev if x=='DEV' else x) for x in args]
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<I',0x0BADF00D))
    for i,v in enumerate(a): h.wr(esp+4+4*i, struct.pack('<I', v & 0xffffffff))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,ecx); uc.reg_write(UC_X86_REG_EDX,edx)
    trace=[]
    def hk(u,address,size,user):
        if len(trace)<6: trace.append(hex(address))
        return False
    uc.hook_add(UC_HOOK_CODE,hk)
    try: uc.emu_start(fn,0x0BADF00D,count=n)
    except Exception as e: pass
    return dict(frames=[b.hex(' ') for b in h.feature_reports], trace=trace, bufbytes=h.rd(buf,16).hex(' '))
print(run(0x448e0a, ['DEV',0x0123,'BUF'], 8, 8))

