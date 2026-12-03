# 2_static

| 文件 | 内容 |
|---|---|
| `oem_text.asm.gz` | `OemDrv.exe` 全量反汇编（objdump -d -M intel，0x401000–0x576060） |
| `proto_447be0.txt` | 命令层（GetData/SendCMD 等）的 r2 反汇编 |

解压查看：`gunzip -k oem_text.asm.gz`

关键地址速查见 `../docs/reverse-notes.md`。
