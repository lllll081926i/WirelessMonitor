#!/usr/bin/env python3
"""
Electron app.asar 解包器（纯 Python，无第三方依赖）。

asar 格式：
    [0..3]   uint32 = 4
    [4..7]   uint32 = header_size          (pickle 总长度)
    [8..11]  uint32 = 4
    [12..15] uint32 = json_size            (目录树 JSON 的字节数)
    [16 .. 16+json_size)  目录树 JSON
    [16+header_size ..]   按 offset 顺序拼接的文件体

用法：
    python3 asar_extract.py app.asar out_dir

出处：本项目解 GameSir Connect 1.17.5 的 app.asar 时写的，
      4165 个文件全部原样还原（保留目录结构）。
"""

from __future__ import annotations

import json
import os
import struct
import sys


def extract(asar_path: str, out_dir: str) -> int:
    with open(asar_path, "rb") as f:
        head = f.read(16)
        if len(head) < 16:
            raise ValueError("文件太短，不是 asar")
        _, header_size, _, json_size = struct.unpack("<IIII", head)
        header = f.read(json_size).decode("utf-8", "replace")
        tree = json.loads(header)["files"]
        base = 16 + header_size

        count = 0
        stack = [("", tree)]
        while stack:
            prefix, node = stack.pop()
            for name, meta in node.items():
                path = os.path.join(prefix, name)
                if "files" in meta:
                    stack.append((path, meta["files"]))
                    continue
                offset = meta.get("offset")
                size = meta.get("size", 0)
                target = os.path.join(out_dir, path)
                os.makedirs(os.path.dirname(target) or out_dir, exist_ok=True)
                if offset is None:          # 空文件/符号占位
                    open(target, "wb").close()
                    continue
                f.seek(base + int(offset))
                blob = f.read(int(size))
                with open(target, "wb") as o:
                    o.write(blob)
                count += 1
    return count


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    asar, out = sys.argv[1], sys.argv[2]
    n = extract(asar, out)
    print(f"extracted {n} files -> {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
