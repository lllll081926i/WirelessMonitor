"""后台只读守护：每秒检查一次在线位，在线就立刻 dump 灯光相关 EEPROM 并退出。

只用命令 0x03（在线位）与 0x08（EEPROM 读）。不写任何 EEPROM。
"""
import time, sys, os
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'code'))
import dareu950 as d

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'light_live.txt')
DEADLINE = time.time() + 600

lines = []
def log(s):
    lines.append(s)
    with open(OUT, 'w', encoding='utf-8') as f:
        f.write('\n'.join(lines) + '\n')

log('守护启动 %s' % time.strftime('%H:%M:%S'))
try:
    dev = d.A950.open()
except Exception as e:
    log('打开失败: %s' % e)
    raise SystemExit(1)

log('已连接 %s' % dev.transport)
while time.time() < DEADLINE:
    online = dev.is_online()
    if online:
        log('在线位 = 1（%s），开始 dump' % time.strftime('%H:%M:%S'))
        light = dev.read_lighting(zones=True)
        log('--- describe ---')
        log(light.describe())
        log('--- raw ---')
        for k, v in light.raw.items():
            if isinstance(v, (bytes, bytearray)):
                log('  %-10s %s' % (k, bytes(v).hex(' ')))
        full = dev.read_eeprom(0, 0x100)
        if full:
            with open(os.path.join(os.path.dirname(OUT), 'eeprom_readonly.bin'), 'wb') as f:
                f.write(full)
            for i in range(0, len(full), 16):
                log('%04x  %s' % (i, full[i:i + 16].hex(' ')))
        break
    time.sleep(1.0)
    if int(time.time()) % 10 == 0:
        log('%s 在线位 = %s' % (time.strftime('%H:%M:%S'), online))
dev.close()
log('结束')
