"""一键复现：用 unicorn 跑厂商自己的代码，导出我们文档里所有帧证据。"""
import sys, struct, json, io, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'code'))
import dareu950 as d
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import harness
from unicorn.x86_const import *

def new_h(count=1):
    h = harness.Harness(); dev = h.make_dev(); h.wr32(0x5eeddc, count)
    h.hooks.pop(0x4485a0, None)
    orig = h.handle_api
    def patched(dll, fn):
        if fn == 'HidD_SetFeature':
            uc = h.uc; esp = uc.reg_read(UC_X86_REG_ESP)
            h.feature_reports.append(bytes(uc.mem_read(h.rd32(esp+8), h.rd32(esp+12))))
            h.std_ret(1, 12); return
        return orig(dll, fn)
    h.handle_api = patched
    return h, dev

def call(h, addr, args, ecx=0, edx=None, n=400000):
    uc = h.uc; esp = 0x21010000 - 0x800
    h.wr(esp, b'\x00'*0x400); h.wr(esp, struct.pack('<I', 0x0BADF00D))
    for i, a in enumerate(args):
        h.wr(esp+4+4*i, struct.pack('<I', a & 0xffffffff))
    uc.reg_write(UC_X86_REG_ESP, esp); uc.reg_write(UC_X86_REG_ECX, ecx)
    if edx is not None: uc.reg_write(UC_X86_REG_EDX, edx)
    h.feature_reports.clear()
    try:
        uc.emu_start(addr, 0x0BADF00D, count=n)
        ret = uc.reg_read(UC_X86_REG_EAX)
    except Exception:
        ret = 'EXC@%s' % hex(uc.reg_read(UC_X86_REG_EIP))
    return ret, [b.hex(' ') for b in h.feature_reports]

def buf(h, data, pad=0x60):
    a = h.m32(0x40+pad); h.wr(a, bytes(data)+b'\x00'*pad); return a

out = []
def log(title, ret, frames, extra=''):
    out.append((title, ret, frames, extra))
    print('##', title, flush=True)
    print('   ret =', ret)
    for f in frames: print('   TX ', f)
    if extra: print('   ', extra)

# 1) 电量查询帧（命令 4）
h, dev = new_h()
h.rx_default = {4: [bytes([4,0,0,0,0,0x57,1,0,0,0,0,0,0,0,0,0])]}
p1 = h.m32(4); p2 = h.m32(4)
ret, frames = call(h, 0x449520, [p1, p2], ecx=dev)
log('battery query (0x449520 -> cmd 4)', ret, frames,
    'power=%d charging=%d' % (h.rd32(p1), h.rd32(p2)))

# 各路电量取值
for b5, b6 in ((0,1),(100,0),(57,1)):
    h, dev = new_h()
    h.rx_default = {4: [bytes([4,0,0,0,0,b5,b6,0,0,0,0,0,0,0,0,0])]}
    p1 = h.m32(4); p2 = h.m32(4)
    call(h, 0x449520, [p1, p2], ecx=dev)
    log('  decode body[5]=%d body[6]=%d' % (b5, b6), 'ok', [],
        'power=%d charging=%d' % (h.rd32(p1), h.rd32(p2)))

# 2) 握手 / 状态命令
for cmd, addr, args in ((0x10, 0x448970, None), (3, 0x448740, None), (0x0e, 0x4487d0, None)):
    h, dev = new_h()
    h.rx_default = {cmd: [bytes([cmd,0]+[0]*14)]}
    ret, frames = call(h, addr, [0], ecx=dev)
    log('status cmd 0x%02x (0x%X)' % (cmd, addr), ret, frames)

# 3) EEPROM 写：地址字段
for addr in (0x0000, 0x000C, 0x002C, 0x0060, 0x00AF, 0x0123, 0x1234):
    h, dev = new_h()
    h.rx_default = {7: [bytes([7,0]+[0]*14)]}
    b = buf(h, [0xAA, 0xBB])
    ret, frames = call(h, 0x448a50, [dev, addr, b], ecx=0, edx=2)
    log('EEPROM write addr=%#06x len=2' % addr, ret, frames)

# 4) 分块写
h, dev = new_h()
h.rx_default = {7: [bytes([7,0]+[0]*14)]}
b = buf(h, list(range(0x11, 0x25)))
ret, frames = call(h, 0x448a50, [dev, 0x2C, b], ecx=10, edx=0x14)
log('EEPROM write addr=0x2C len=0x14 chunk=10', ret, frames)

# 5) 灯光表（8 分区 / 16 分区）
h, dev = new_h()
h.rx_default = {7: [bytes([7,0]+[0]*14)]}
b = buf(h, [0xFF,0,0,0x56, 0,0xFF,0,0x56])
ret, frames = call(h, 0x448f20, [dev, 0], ecx=0x03, edx=b)
log('LED 8-zone mask=0x3 base=0x2C', ret, frames)

h, dev = new_h()
h.rx_default = {7: [bytes([7,0]+[0]*14)]}
b = buf(h, [1,2,3,0x4F, 4,5,6,0x46])
ret, frames = call(h, 0x449280, [dev, 0], ecx=0xFF, edx=b)
log('LED 16-zone mask=0xFF base=0x60', ret, frames)

# 6) DPI 表
h, dev = new_h()
h.rx_default = {7: [bytes([7,0]+[0]*14)]}
b = buf(h, [0x90,0x01,0x10,0xB4, 0x20,0x03,0x30,0x02])
ret, frames = call(h, 0x449040, [dev, 0x0C, b], ecx=0, edx=2)
log('DPI table addr=0x0C', ret, frames)

# 7) TellDrvStatus
for data in (0, 1):
    h, dev = new_h()
    h.rx_default = {2: [bytes([2,0]+[0]*14)]}
    uc = h.uc; esp = 0x21010000-0x800
    h.wr(esp, b'\x00'*0x400); h.wr(esp, struct.pack('<III', 0x0BADF00D, 0, data))
    uc.reg_write(UC_X86_REG_ESP, esp); uc.reg_write(UC_X86_REG_ECX, dev)
    uc.reg_write(UC_X86_REG_EBX, 2)
    h.feature_reports.clear()
    try: uc.emu_start(0x4485a0, 0x0BADF00D, count=200000)
    except Exception: pass
    log('TellDrvStatus(bData=%d)' % data, 'ok', [b.hex(' ') for b in h.feature_reports])

# 8) 灯效模式块（UI 1..7）
def vendor_led(mode, ci, c2, rgb):
    h, _ = new_h()
    uc = h.uc
    PROF = h.m32(0x1000); h.wr(PROF, b'\x00'*0x1000)
    h.wr32(PROF+0x7b4, mode); h.wr32(PROF+0x7b8, ci); h.wr32(PROF+0x7bc, c2)
    h.wr32(PROF+0x7c0, rgb[0]); h.wr32(PROF+0x7c1, rgb[1]); h.wr32(PROF+0x7c2, rgb[2])
    CFG = h.m32(0x40); h.wr(CFG, b'\x00'*0x40); h.wr32(0x6015a8, CFG); h.wr32(CFG+0x618, 1)
    pl = []
    def hk(emu, u):
        sp = u.reg_read(UC_X86_REG_ESP); n = u.reg_read(UC_X86_REG_ECX); src = emu.rd32(sp+8)
        pl.append(bytes(emu.rd(src, max(1, min(n, 16)))))
        return False
    h.hooks[0x449630] = hk
    sp = 0x21010000 - 0x800
    h.wr(sp, b'\x00'*0x200); h.wr32(sp+0x1c, h.dev); h.wr32(sp+0x20, h.dev)
    uc.reg_write(UC_X86_REG_ESP, sp); uc.reg_write(UC_X86_REG_EBP, PROF)
    uc.reg_write(UC_X86_REG_EBX, 0); uc.reg_write(UC_X86_REG_ECX, 0)
    uc.reg_write(UC_X86_REG_EDI, 0x1234)
    h.rx_default = {7: [bytes([7,0]+[0]*14)], 8: [bytes([8,0]+[0]*14)]}
    try: uc.emu_start(0x40fee6, 0x4100eb, count=400000)
    except Exception: pass
    return pl[0] if pl else b''

for ui in range(1, 8):
    p = vendor_led(ui, 1, 2, (0x11, 0x22, 0x33))
    log('LED mode UI=%d (rgb=11 22 33, ci=1, c2=2)' % ui, 'ok',
        [d.build_frame(p).hex(' ')] if p else [])

open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'evidence', 'verify.log'),'w').write(
    '\n'.join('## %s\n   ret=%s\n%s%s' % (t, r,
        ''.join('   TX  %s\n' % f for f in fr),
        ('   %s\n' % ex) if ex else '') for t, r, fr, ex in out))
print('\n写入 evidence/verify.log')

