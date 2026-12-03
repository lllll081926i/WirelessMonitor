# 3_emu —— 复现一切

这套脚本用 unicorn 把 `OemDrv.exe` 跑起来，直接调用厂商自己的协议函数，
从而取得“它真正会发给设备的字节”，不需要真鼠标。

## 三个文件就够

| 文件 | 作用 |
|---|---|
| `emu2.py` | 把 PE 按 section 映射进 unicorn，所有 import 换成一字节 `ret` stub，可调用任意函数 |
| `harness.py` | 在上面的基础上 hook 掉 `GetData`/`SendCMD`/清队列，做成“假的 USB 设备” |
| `verify_all.py` | 用上面的能力跑遍电量、EEPROM 写、灯表、DPI、状态命令，输出 `../evidence/verify.log` |

```bash
python3 verify_all.py
```

## 关键约定（踩过的坑）

1. **thiscall**：`ecx` = this；`SendCMD` 的命令字在 **`ebx`**，不在栈上。
2. **锁对象 stub 必须 `ret 4`**：`xor eax,eax; ret 4`，
   写成 `ret` 会让 `[esp+4]` 之后的参数全部错位，抓到的地址全是错的。
3. **`0x4497F0`（清接收队列）必须 stub**：它遍历链表并 `free`，
   模拟环境里没有堆，会直接崩。
4. **`0x449630` 的签名**：`edi` = 目标缓冲，`ecx` = payload 长度，
   `[esp+4]` = hDev，`[esp+8]` = payload 指针。

## `experiments/`

历史实验脚本，编号越大越晚。结论已经进了 `docs/`，这些留着是为了可追溯：

| 脚本 | 干了什么 |
|---|---|
| `t13.py`、`t150.py`、`t151.py` | 组帧 + EEPROM 地址扫描（现结论的来源） |
| `t152.py`~`t160.py` | 灯表 / DPI 写入参数排查 |
| `t170.py`~`t172.py` | EEPROM 读路径尝试（未跑通，见 unknowns 第 1 条） |
| `t180.py`、`t181.py` | ApplyProfile 的 LED 分支，逐模式取字节 |
| `t183.py` | 模式 0 的“读-改-写”路径尝试（未成功） |
