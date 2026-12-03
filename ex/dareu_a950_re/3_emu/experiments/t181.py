import sys, os, struct; sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '3_emu'))
import harness
from unicorn.x86_const import *
def vendor(mode, ci, c2, rgb):
    h=harness.Harness(); dev=h.make_dev(); h.wr32(0x5eeddc,1)
    uc=h.uc
    PROF=h.m32(0x1000); h.wr(PROF, b'\x00'*0x1000)
    h.wr32(PROF+0x7b4, mode); h.wr32(PROF+0x7b8, ci); h.wr32(PROF+0x7bc, c2)
    h.wr32(PROF+0x7c0, rgb[0]); h.wr32(PROF+0x7c1, rgb[1]); h.wr32(PROF+0x7c2, rgb[2])
    CFG=h.m32(0x40); h.wr(CFG, b'\x00'*0x40); h.wr32(0x6015a8, CFG); h.wr32(CFG+0x618, 1)
    pl=[]
    def hk(emu, uc):
        esp=uc.reg_read(UC_X86_REG_ESP); n=uc.reg_read(UC_X86_REG_ECX); src=emu.rd32(esp+8)
        pl.append(emu.rd(src, max(1,min(n,16))))
        return False
    h.hooks[0x449630]=hk
    esp=0x21010000-0x800
    h.wr(esp, b'\x00'*0x200)
    h.wr32(esp+0x1c, dev); h.wr32(esp+0x20, dev); h.wr32(esp+0x18, 0)
    uc.reg_write(UC_X86_REG_ESP, esp); uc.reg_write(UC_X86_REG_EBP, PROF)
    uc.reg_write(UC_X86_REG_EBX, 0); uc.reg_write(UC_X86_REG_ECX, 0); uc.reg_write(UC_X86_REG_EDI, 0x1234)
    h.rx_default={7:[bytes([7,0]+[0]*14)], 8:[bytes([8,0]+[0]*14)]}
    try: uc.emu_start(0x40fee6, 0x4100eb, count=400000)
    except Exception: pass
    return pl[0].hex(' ') if pl else None
for mode in range(0,8):
    print("mode=%d ->"%mode, vendor(mode, 1, 2, (0x11,0x22,0x33)))

