#!/usr/bin/env python3
"""从 web_index.pretty.js 提取 deviceList[] -> data/device_table.json"""
import json, os, re

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, 'raw', 'pretty', 'web_index.pretty.js')
OUT = os.path.join(ROOT, 'data', 'device_table.json')


def main():
    s = open(SRC, encoding='utf-8', errors='replace').read()
    i = s.find('deviceList: [')
    if i < 0:
        raise SystemExit('deviceList not found')
    p = s.index('[', i)
    depth = 0
    for j in range(p, len(s)):
        if s[j] == '[':
            depth += 1
        elif s[j] == ']':
            depth -= 1
            if depth == 0:
                body = s[p:j + 1]
                break
    rows = []
    for ent in re.findall(r'\{[^{}]*vendorId[^{}]*\}', body):
        d = {}
        for k, v in re.findall(r'(\w+):\s*("(?:[^"\\]|\\.)*"|true|false|!0|!1|-?\d+)', ent):
            if v in ('true', '!0'):
                v = True
            elif v in ('false', '!1'):
                v = False
            elif v.startswith('"'):
                v = v[1:-1]
            else:
                v = int(v)
            d[k] = v
        rows.append(d)
    json.dump(rows, open(OUT, 'w'), ensure_ascii=False, indent=1)
    print('devices:', len(rows))


if __name__ == '__main__':
    main()
