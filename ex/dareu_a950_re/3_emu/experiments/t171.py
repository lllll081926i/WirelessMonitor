import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
from unicorn import UC_HOOK_CODE
h=harness.Harness(); dev=h.make_dev(); h.wr32(0x5eeddc,1)
uc=h.uc
pay=[]
def hk(emu, uc):
    esp=uc.reg_read(UC_X86_REG_ESP)
    n=uc.reg_read(UC_X86_REG_ECX); src=emu.rd32(esp+8)
    pay.append(emu.rd(src, max(1,min(n,16))).hex(' '))
    return False
h.hooks[0x449630]=hk
buf=h.m32(0x40); h.wr(buf, b'\x00'*0x20)
esp=0x21010000-0x800
h.wr(esp,b'\x00'*0x400)
h.wr(esp, struct.pack('<IIII',0x0BADF00D, dev, 0x0123, 8))
uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX, 0); uc.reg_write(UC_X86_REG_EDX, 0)
h.rx_default={8:[bytes([8,0]+list(range(0x20,0x2E)))]}
try: uc.emu_start(0x448db0,0x0BADF00D,count=600000)
except Exception as e: print("EXC",e)
print("payloads:", pay)
print("buf:", h.rd(buf,16).hex(' '))
print("ret", hex(uc.reg_read(UC_X86_REG_EAX)))

