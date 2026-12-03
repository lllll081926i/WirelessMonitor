import sys, os, struct
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '3_emu'))
from harness import Harness
from unicorn.x86_const import *
h=Harness(); uc=h.uc
DST = h.m32(0x80)
DBG=[]
def hk(emu,uc):
    DBG.append(dict(bl=uc.reg_read(UC_X86_REG_EBX)&0xff,
                    eax=uc.reg_read(UC_X86_REG_EAX),
                    edi=uc.reg_read(UC_X86_REG_EDI)))
    return False
def build(payload, hdev=0x7777, ln=None):
    h.wr(DST, b'\x00'*0x80)
    src=h.m32(0x80); h.wr(src, bytes(payload)+b'\x00'*0x60)
    n = ln if ln is not None else len(payload)
    esp = 0x21010000-0x400
    h.wr(esp, b'\x00'*0x200)
    # layout: [esp]=ret,[esp+4]=arg1(hdev),[esp+8]=arg2(src)
    h.wr(esp, struct.pack('<III', 0x0BADF00D, hdev, src))
    uc.reg_write(UC_X86_REG_ESP, esp)
    uc.reg_write(UC_X86_REG_EDI, DST)
    uc.reg_write(UC_X86_REG_ECX, n)
    h.feature_reports.clear(); DBG.clear()
    uc.emu_start(0x449630, 0x0BADF00D, count=100000)
    return h.rd(DST,17)
for t in ([],[0x02,0x01],[0x04],[0x10,0x01],[0x08,1,1,0x64,0,0,0],list(range(1,16)),[0xff]*15):
    p=build(bytes(t))
    s=sum(p[:16])&0xff
    print("payload %-46s pkt %s | sum=%02x 55-sum=%02x chk=%02x %s"%(
      bytes(t).hex(' '),p.hex(' '),s,(0x55-s)&0xff,p[16],'OK' if ((0x55-s)&0xff)==p[16] else 'MISMATCH'))
