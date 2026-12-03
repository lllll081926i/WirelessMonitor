#!/usr/bin/env python3
"""从 data/enums.json 生成 12_协议枚举全集.md（含中文说明）。"""
import json, os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
E = json.load(open(os.path.join(ROOT, 'data', 'enums.json'), encoding='utf-8'))

TITLES = {
    'ea': '鼠标 Flash 协议命令（reportId 8 家族，`da`）',
    'ta': '鼠标 Flash 偏移表（`da.flashData` 索引）',
    'Aa': '鼠标按键功能类型（`da` 的 KeyFunction 首字节）',
    'ia': '配对状态',
    'aa': '连接状态',
    'zs': '键盘功能块命令（arbit / FLASH68，`mn`）',
    'fn': '按键动作设备类型（arbit）',
    'Sn': '按键动作类型（arbit）',
    'pr': '鼠标命令（`vgn-ldMs`，reportId 160）',
    'yr': '连接状态（ldMs）',
    'Ql': '键盘命令（`vgn-rongyuan` Neon75 系，feature reportId 0）',
    'hc': '键盘命令（`vgn-weisheng` V98Pro/S99/VXE75，reportId 4）',
    'bc': '按键动作类型（weisheng）',
    'jc': '鼠标命令（`yongjiaxin`，reportId 0，0x55 帧头）',
    'Yc': '按键动作类型（yongjiaxin）',
    'Zc': '连接状态（yongjiaxin）',
    'Ad': '按键动作类型（beiying）',
    'Bd': '按键动作类型（Td/N87）',
    'Qd': '鼠标命令（`vgn-king` Dragonfly King，reportId 32）',
    'Fd': '按键动作类型（king）',
    'Ud': '连接状态（king）',
    'Wd': '按键动作类型（king/beiying 共用）',
    'zd': '按键动作类型（补充）',
    'Jd': '鼠标命令（`vgn-ry-mouse`，feature reportId 0）',
    'qd': '鼠标按键功能类型（ry-mouse）',
    '_d': '连接状态（ry-mouse）',
}
ORDER = ['ea', 'ta', 'Aa', 'ia', 'aa', 'Qd', 'Fd', 'Ud', 'Wd', 'zd', 'jc', 'Yc', 'Zc',
         'pr', 'yr', 'Jd', 'qd', '_d', 'Ql', 'hc', 'bc', 'zs', 'fn', 'Sn', 'Ad', 'Bd']


def main():
    out = ['# 05 · 协议枚举全集\n\n',
           '> 由 `tools/gen_enum_doc.py` 从 `data/enums.json` 生成；变量名保持原样（与 JS 源码一一对应）。\n',
           '> 数值均为十进制，括号内为十六进制。负值表示"逻辑值"，写帧时按 `& 0xFF` 取字节。\n']
    seen = set()
    for k in ORDER + list(E):
        if k in seen or k not in E:
            continue
        seen.add(k)
        out.append(f"\n## `{k}` — {TITLES.get(k, '（未命名枚举）')}\n\n")
        out.append('| 值 | 十六进制 | 名称 |\n|---|---|---|\n')
        for name, val in sorted(E[k].items(), key=lambda x: x[1]):
            out.append(f"| {val} | 0x{val & 0xFFFFFFFF:X} | {name} |\n")
    open(os.path.join(ROOT, 'docs', '12_协议枚举全集.md'), 'w').write(''.join(out))
    print('written, enums:', len(seen))


if __name__ == '__main__':
    main()
