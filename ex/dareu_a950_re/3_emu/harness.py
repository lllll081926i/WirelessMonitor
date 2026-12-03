import struct, sys
sys.path.insert(0, __file__.rsplit('/',1)[0])
from emu2 import Emu, DATA, HEAP, CODE
from unicorn.x86_const import *

VTBL    = DATA + 0x400
STUB    = DATA + 0x500      # xor eax,eax; ret
LOCKW   = DATA + 0x600      # lock wrapper object (this of lock calls)
LOCKO   = DATA + 0x700      # object pointed by [dev+0x440]

class Harness(Emu):
    """Emulates the CUSBDriver command layer.

    Hooks:
      0x447be0  GetData(nCmdID, out16)  -> answered from rx queue
      0x4485a0  SendCMD(nCmdID, bData)  -> recorded
    """
    def __init__(self):
        super().__init__()
        self.wr(STUB, b'\x31\xc0\xc2\x04\x00')  # xor eax,eax; ret 4  (thiscall lock/Unlock)
        self.wr(VTBL, struct.pack('<8I', *([STUB]*8)))
        self.wr(LOCKW, struct.pack('<8I', *([STUB]*8)))
        self.wr(LOCKO, b'\x00'*0x40)
        self.wr32(LOCKO+0x0c, STUB)   # "lock" method
        self.wr32(LOCKO+0x14, STUB)   # "unlock" method
        self.tx = []
        self.rx_queue = {}
        self.rx_default = {}
        self.cmd_log = []
        self.hooks[0x447be0] = self._h_getdata
        self.hooks[0x4485a0] = self._h_sendcmd
        self.hooks[0x4497f0] = lambda emu, uc: (emu.std_ret(0,0), True)[1]  # clear rx queue (no CRuntime)
    def make_dev(self, hdev=0x7777):
        dev = self.m32(0x8000)
        self.wr(dev, b'\x00'*0x8000)
        self.wr32(dev+0x20, hdev)
        self.wr32(dev+0x440, LOCKO)
        self.dev = dev
        return dev
    def _h_getdata(self, emu, uc):
        esp = uc.reg_read(UC_X86_REG_ESP)
        cmd = self.rd32(esp+4); out = self.rd32(esp+8)
        self.cmd_log.append(('get', cmd))
        q = self.rx_queue.get(cmd) or list(self.rx_default.get(cmd, []))
        if q:
            payload = q.pop(0); self.rx_queue[cmd] = q
            # the real GetData copies the 16-byte block to out+4 (block[0] == cmd echo)
            self.wr(out+4, bytes(payload) + b'\x00'*(16-len(payload)))
            self.std_ret(1, 0)
        else:
            self.std_ret(0xffffffff, 0)
        return True
    def _h_sendcmd(self, emu, uc):
        esp = uc.reg_read(UC_X86_REG_ESP)
        cmd = self.rd32(esp+4); data = self.rd32(esp+8) & 0xff
        self.cmd_log.append(('send', cmd, data))
        self.std_ret(1, 0)
        return True
    def raw_build(self, payload, hdev=0x7777):
        """Call the 17-byte feature-report builder at 0x449630."""
        dst = self.m32(0x40); self.wr(dst, b'\x00'*0x40)
        src = self.m32(0x40); self.wr(src, bytes(payload)+b'\x00'*0x30)
        esp = 0x21010000-0x400
        self.wr(esp, b'\x00'*0x200)
        self.wr(esp, struct.pack('<III', 0x0BADF00D, hdev, src))
        uc = self.uc
        uc.reg_write(UC_X86_REG_ESP, esp)
        uc.reg_write(UC_X86_REG_EDI, dst)
        uc.reg_write(UC_X86_REG_ECX, len(payload))
        self.feature_reports.clear()
        uc.emu_start(0x449630, 0x0BADF00D, count=200000)
        return self.rd(dst, 17)
