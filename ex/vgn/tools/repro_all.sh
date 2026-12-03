#!/usr/bin/env bash
# 从安装包一路复现到文档（Linux，需 7z / node / python3）
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
EXE="${1:-}"
[ -z "$EXE" ] && { echo "用法: $0 /path/to/VGN_VHUB_installer.exe"; exit 1; }

cd "$ROOT"
echo "== 1. NSIS 解包"
7z x -y "$EXE" -o02_extract >/dev/null
7z x -y '02_extract/$PLUGINSDIR/app-64.7z' -o03_app >/dev/null

echo "== 2. asar 解包"
npx --yes @electron/asar extract 03_app/resources/app.asar 03_app/app_asar

echo "== 3. 美化"
mkdir -p raw/pretty raw/classes/web raw/classes/app data
npx --yes prettier@3 --parser babel 03_app/app_asar/dist/renderer/assets/index-ZII-gkBr.js > raw/pretty/app_renderer_index.pretty.js
npx --yes prettier@3 --parser babel 00_web/index-BfN6tzNB.js > raw/pretty/web_index.pretty.js

# 后续脚本读取 raw/pretty/ 下的两类美化 JS，产物统一写入 data/
echo "== 4. 结构化"
python3 tools/extract_classes.py || true
python3 tools/dump_frames.py || true
python3 tools/build_enums.py  2>/dev/null || true
python3 tools/extract_device_table.py 2>/dev/null || true

echo "== 5. 生成文档"
python3 tools/gen_device_doc.py
python3 tools/gen_enum_doc.py
echo "done"
