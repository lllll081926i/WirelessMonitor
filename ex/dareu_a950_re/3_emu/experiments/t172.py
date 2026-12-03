import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
h=harness.Harness(); dev=h.make_dev(); h.wr32(0x5eeddc,1)
uc=h.uc
pay=[]
def hk(emu, uc):
    esp=uc.reg_read(UC_X86_REG_ESP)
    n=uc.reg_read(UC_X86_REG_ECX); src=emu.rd32(esp+8)
    pay.append(emu.rd(src, max(1,min(n,16))).hex(' '))
    return False
h.hooks[0x449630]=hk
def go(args, ecx=0, edx=0, want=None):
    b=h.m32(0x60); h.wr(b,b'\x00'*0x30)
    a=[b if x=='BUF' else (dev if x=='DEV' else x) for x in args]
    esp=0x21010000-0x800
    h.wr(esp,b'\x00'*0x400); h.wr(esp, struct.pack('<I',0x0BADF00D))
    for i,v in enumerate(a): h.wr(esp+4+4*i, struct.pack('<I',v & 0xffffffff))
    uc.reg_write(UC_X86_REG_ESP,esp); uc.reg_write(UC_X86_REG_ECX,ecx); uc.reg_write(UC_X86_REG_EDX,edx)
    h.rx_default={8:[bytes([8,0]+list(range(0x20,0x2E)))]}
    pay.clear()
    try: uc.emu_start(0x448db0,0x0BADF00D,count=600000)
    except Exception as e: return 'EXC', [], ''
    return hex(uc.reg_read(UC_X86_REG_EAX)), list(pay), h.rd(b,16).hex(' ')
print("ecx=dev args=(0x0123, 8):", go([0x0123,8], ecx=dev))
print("ecx=dev args=(0x0123, BUF):", go([0x0123,'BUF'], ecx=dev))
print("ecx=dev args=(0x0123, 8, BUF):", go([0x0123,8,'BUF'], ecx=dev))
print("ecx=dev args=(8, 0x0123, BUF):", go([8,0x0123,'BUF'], ecx=dev))

