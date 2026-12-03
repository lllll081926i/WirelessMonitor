import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
h=harness.Harness(); dev=h.make_dev(); h.wr32(0x5eeddc,1)
uc=h.uc
# fake profile struct: ebp = PROF, fields per ApplyProfile
PROF = h.m32(0x1000); h.wr(PROF, b'\x00'*0x1000)
def setf(off,val): h.wr32(PROF+off, val)
# g_6015a8 -> config object with flags
CFG = h.m32(0x40); h.wr(CFG, b'\x00'*0x40)
h.wr32(0x6015a8, CFG)
h.wr32(CFG+0x618, 1)   # ShowMainEffect?
setf(0x7b4, 1)         # mode = 1 (呼吸)
setf(0x7b8, 1)         # color index
setf(0x7bc, 2)         # color2 index
setf(0x7c0, 0x11)      # R
setf(0x7c1, 0x22)      # G
setf(0x7c2, 0x33)      # B
payloads=[]
def hk(emu, uc):
    esp=uc.reg_read(UC_X86_REG_ESP)
    n=uc.reg_read(UC_X86_REG_ECX); src=emu.rd32(esp+8)
    payloads.append(emu.rd(src, max(1,min(n,16))).hex(' '))
    return False
h.hooks[0x449630]=hk
# run from 0x40FEE6 (start of the LED branch) with ebp=PROF, ebx=0
esp=0x21010000-0x800
h.wr(esp, b'\x00'*0x200)
h.wr32(esp+0x1c, dev)     # [esp+0x1c] used as 'this'
h.wr32(esp+0x20, dev)
h.wr32(esp+0x18, 0)
uc.reg_write(UC_X86_REG_ESP, esp)
uc.reg_write(UC_X86_REG_EBP, PROF)
uc.reg_write(UC_X86_REG_EBX, 0)
uc.reg_write(UC_X86_REG_ECX, 0)
uc.reg_write(UC_X86_REG_EDI, 0x1234)
h.rx_default={7:[bytes([7,0]+[0]*14)], 8:[bytes([8,0]+[0]*14)]}
try:
    uc.emu_start(0x40fee6, 0x4100eb, count=400000)
except Exception as e:
    print("stop:", e, hex(uc.reg_read(UC_X86_REG_EIP)))
print("payloads:", payloads)

