import os
import pefile, struct
from unicorn import *
from unicorn.x86_const import *

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
pe = pefile.PE(ROOT + '/OemDrv.exe')
IB = pe.OPTIONAL_HEADER.ImageBase
STACK  = 0x21000000
STACKSZ= 0x100000
CODE   = 0x30000000        # 623 import stubs, one byte each
DATA   = 0x30100000
HEAP   = 0x40000000
HEAPSZ = 0x400000

class Emu:
    def __init__(self, hooks=None, verbose=False):
        self.verbose = verbose
        self.uc = Uc(UC_ARCH_X86, UC_MODE_32)
        for s in pe.sections:
            va = IB + s.VirtualAddress
            vs = max(s.Misc_VirtualSize, s.SizeOfRawData)
            if vs == 0: continue
            self.uc.mem_map(va, (vs+0xfff)&~0xfff)
            d = s.get_data()
            if d: self.uc.mem_write(va, d[:vs])
        for base,size in ((CODE,0x1000),(DATA,0x2000),(STACK,STACKSZ),(HEAP,HEAPSZ)):
            self.uc.mem_map(base,size)
        self.uc.mem_write(CODE, b'\xc3'*0x1000)
        self.heap = HEAP+0x1000
        self.api = {}
        self.stub = {}
        n = 0
        for e in pe.DIRECTORY_ENTRY_IMPORT:
            dll = e.dll.decode().lower()
            for i in e.imports:
                if not i.address: continue
                fn = i.name.decode() if i.name else 'ord%d'%i.ordinal
                addr = CODE+n
                self.uc.mem_write(i.address, struct.pack('<I', addr))
                self.stub[addr] = (dll, fn)
                n += 1
        self.api_by_name = {}
        for a,(dll,fn) in self.stub.items():
            self.api_by_name.setdefault(fn, []).append(a)
        self.log = []
        self.calls = []
        self.feature_reports = []
        self.responses = []
        self.hooks = hooks or {}
        self.uc.hook_add(UC_HOOK_CODE, self._code)
        self.uc.hook_add(UC_HOOK_MEM_UNMAPPED, self._unmapped)
        # disable OutputDebugStringW by writing 0 to its IAT-free pointer 0x5fca74 (pfn), 0x5fca70 flag
        self.wr32(0x5fca70, 0)
        self.wr32(0x5fca74, CODE)
        self.cur = None
    # ---- helpers
    def rd(self,a,n): return bytes(self.uc.mem_read(a,n))
    def rd32(self,a): return struct.unpack('<I', self.uc.mem_read(a,4))[0]
    def wr(self,a,b): self.uc.mem_write(a,b)
    def wr32(self,a,v): self.uc.mem_write(a, struct.pack('<I', v & 0xffffffff))
    def m32(self,n=0x100):
        a=self.heap; self.heap += (n+15)&~15; return a
    def mstr(self, data: bytes):
        a=self.m32(len(data)+1); self.wr(a, data+b'\x00'); return a
    def push(self,v):
        esp=self.uc.reg_read(UC_X86_REG_ESP)-4
        self.wr32(esp, v); self.uc.reg_write(UC_X86_REG_ESP, esp)
    def std_ret(self, val, nargs):
        uc=self.uc
        esp=uc.reg_read(UC_X86_REG_ESP)
        ra=self.rd32(esp)
        uc.reg_write(UC_X86_REG_ESP, esp+4+nargs)
        uc.reg_write(UC_X86_REG_EAX, val & 0xffffffff)
        uc.reg_write(UC_X86_REG_EIP, ra)
    def _unmapped(self, uc, access, address, size, value, user):
        page = address & ~0xfff
        try: uc.mem_map(page, 0x1000)
        except UcError: return False
        return True
    def _code(self, uc, address, size, user):
        if address in self.hooks:
            if self.hooks[address](self, uc) is True: return
        if address in self.stub:
            dll, fn = self.stub[address]
            self.calls.append((dll,fn))
            self.handle_api(dll, fn)
    # ---- default api behaviour
    def handle_api(self, dll, fn):
        uc=self.uc
        esp=uc.reg_read(UC_X86_REG_ESP)
        def arg(i): return self.rd32(esp+4+4*i)
        if fn in ('Sleep','OutputDebugStringW','CloseHandle','SetEvent','ReleaseMutex'):
            self.std_ret(1 if fn!='Sleep' else 0, 4); return
        if fn=='GetLastError': self.std_ret(0,0); return
        if fn=='CreateEventW': self.std_ret(0x4141,16); return
        if fn=='WaitForSingleObject': self.std_ret(0,8); return
        if fn=='ReadFile': self.std_ret(0,20); return
        if fn=='WriteFile': self.std_ret(1,20); return
        if fn=='HidD_SetFeature':
            buf=self.rd(arg(1), arg(2))
            self.feature_reports.append(buf)
            self.std_ret(1,12); return
        if fn=='HidD_GetAttributes':
            # HIDD_ATTRIBUTES {Size, VendorID, ProductID, VersionNumber}
            p=arg(1)
            self.wr(p, struct.pack('<IHHH', 12, 0x260d, 0x1084, 0x0100))
            self.std_ret(1,8); return
        if fn in ('HidD_GetProductString','HidD_GetPreparsedData'):
            if fn=='HidD_GetPreparsedData': self.wr32(arg(1), 0x500000)
            else: self.wr(arg(1), 'A950 Wireless Mouse'.encode('utf-16le')+b'\x00\x00')
            self.std_ret(1,12 if fn=='HidD_GetProductString' else 8); return
        if fn=='HidP_GetCaps':
            p=arg(1)
            self.wr(p, struct.pack('<HHHHHHHHHH', 0x11,1,1,64, 0x21,1,1,64, 0,0))
            self.std_ret(0x110000,8); return
        self.log.append('UNHANDLED %s!%s'%(dll,fn))
        self.std_ret(0,0)
    # ---- call a function
    def call(self, addr, args, ecx=0, timeout=200000, ret_sentinel=0x0BADF00D):
        uc=self.uc
        esp = STACK+STACKSZ-0x400
        self.wr(esp, b'\x00'*0x200)
        uc.reg_write(UC_X86_REG_ESP, esp)
        for a in reversed(args): self.push(a)
        self.push(ret_sentinel)
        uc.reg_write(UC_X86_REG_ECX, ecx)
        try:
            uc.emu_start(addr, ret_sentinel, count=timeout)
        except UcError as e:
            return ('ERR', str(e), uc.reg_read(UC_X86_REG_EIP))
        return ('OK', uc.reg_read(UC_X86_REG_EAX))
