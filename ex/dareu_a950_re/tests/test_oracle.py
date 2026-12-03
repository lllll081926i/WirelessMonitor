"""跨校验：把库生成的每一帧喂给厂商自己的打包函数 (0x449630)，
要求字节完全一致——即库的编码与固件侧真实编码等价。"""
import sys, os, struct
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'code'))
import dareu950 as d
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '3_emu'))
import harness
from unicorn.x86_const import *

def vendor_pack(payload: bytes) -> bytes:
    h = harness.Harness(); h.wr32(0x5eeddc, 1)
    dst = h.m32(0x40); h.wr(dst, b'\x00'*0x40)
    src = h.m32(0x40); h.wr(src, bytes(payload) + b'\x00'*0x20)
    esp = 0x21010000 - 0x800
    h.wr(esp, b'\x00'*0x400)
    h.wr(esp, struct.pack('<III', 0x0BADF00D, 0x7777, src))
    h.uc.reg_write(UC_X86_REG_ESP, esp)
    h.uc.reg_write(UC_X86_REG_EDI, dst)
    h.uc.reg_write(UC_X86_REG_ECX, len(payload))
    h.feature_reports.clear()
    h.uc.emu_start(0x449630, 0x0BADF00D, count=200000)
    return h.rd(dst, 17)

def split(frames: bytes):
    for i in range(0, len(frames), 17):
        f = frames[i:i+17]
        if len(f) == 17: yield f

CASES = []
CASES.append(('battery', d.make_command(d.CMD_BATTERY)))
CASES.append(('handshake', d.make_command(d.CMD_HANDSHAKE, b'\x00\x01')))
CASES.append(('eeprom 0x2C/2', d.make_eeprom_write(0x2C, bytes([0xAA, 0xBB]))))
CASES.append(('eeprom 0xAF/1', d.make_eeprom_write(0xAF, bytes([0x01]))))
CASES.append(('eeprom 0x2C/0x14', d.make_eeprom_write(0x2C, bytes(range(0x11, 0x25)))))
CASES.append(('led mode', d.encode_led_mode_packet(1, 8, 5, (255, 0, 0))))
CASES.append(('led zones8', d.make_eeprom_write(d.EE_LED_RGB8,
              d.encode_led_table([(255, 0, 0)] * 8))))
CASES.append(('dpi table', d.make_eeprom_write(d.EE_DPI_TABLE,
              d.encode_dpi_table([400, 800, 1600, 3200, 6400]))))

bad = 0; n = 0
for name, frames in CASES:
    for f in split(frames):
        payload = f[1:16]
        want = vendor_pack(payload)
        ok = want == f
        n += 1; bad += not ok
        print(('PASS' if ok else 'FAIL'), '%-16s ours=%s vendor=%s' % (name, f.hex(' '), want.hex(' ')))
print('\n%d 帧比对，失败 %d' % (n, bad))

# --- 追加：灯光模式块 vs 厂商 ApplyProfile(0x40FEE6) 的分支模拟 ---
import harness as _h
from unicorn.x86_const import *
def vendor_led(mode, ci, c2, rgb):
    h = _h.Harness(); dev = h.make_dev(); h.wr32(0x5eeddc, 1)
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
    h.wr(sp, b'\x00'*0x200); h.wr32(sp+0x1c, dev); h.wr32(sp+0x20, dev)
    uc.reg_write(UC_X86_REG_ESP, sp); uc.reg_write(UC_X86_REG_EBP, PROF)
    uc.reg_write(UC_X86_REG_EBX, 0); uc.reg_write(UC_X86_REG_ECX, 0)
    uc.reg_write(UC_X86_REG_EDI, 0x1234)
    h.rx_default = {7: [bytes([7,0]+[0]*14)], 8: [bytes([8,0]+[0]*14)]}
    try: uc.emu_start(0x40fee6, 0x4100eb, count=400000)
    except Exception: pass
    return pl[0] if pl else None

bad2 = 0
for mode in range(1, 8):   # UI 模式 1..7；0 = 未初始化，厂商走“读-改-写”，见 docs
    v = vendor_led(mode, 1, 2, (0x11, 0x22, 0x33))
    ours = d.encode_led_mode_packet(mode, 8, 5, (0x11, 0x22, 0x33), 1, 2)[:17]
    ok = v is not None and v == ours[1:16]   # vendor 抓的是 15 字节 payload
    bad2 += not ok
    print(('PASS' if ok else 'FAIL'), 'mode=%d ours=%s vendor=%s' % (
        mode, ours.hex(' '), v.hex(' ') if v else None))
print('\n灯光模式块比对，失败 %d' % bad2)
sys.exit(1 if (bad or bad2) else 0)
