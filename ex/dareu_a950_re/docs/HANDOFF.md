# 交接说明（给“后续还要做别的事情”）

## 这个文件夹是什么

一次完整的本地逆向工件包：从官方安装包到可运行协议库，带模拟器证据链
**和真机只读验证记录**。全部内容自包含：`docs/` 讲结论，`code/` 能直接跑，
`evidence/` 可复现。

## 现在能做什么

| 能力 | 入口 | 状态 |
|---|---|---|
| 读电量/充电 | `A950.read_status()` / `cli.py status` | **真机验证通过**（100%，10 次稳定） |
| 读设备在线位 | `A950.is_online()` / `cli.py status` | **真机验证通过**（休眠时 0） |
| 读灯光现状 | `A950.read_lighting()` / `cli.py light` | **真机验证通过**（模式/主色/亮度/8 分区色表） |
| 读任意 EEPROM | `A950.read_eeprom()` / `cli.py dump` | **真机验证通过**（单包 ≤10，地址线性） |
| 改灯效模式 | `set_led(...)` | 帧与厂商 oracle 对齐，真机未写测试 |
| 改 8 分区灯色 | `set_zones([...])` | 表编码真机校验位全对，真机未写测试 |
| 改 DPI 档位 | `set_dpi_table(dpis, addr=0x??)` | 编码确定，**地址未确认**，必须显式传 addr |
| 灯光总开关 | `set_led_onoff()` | **语义未确认**（EE 0xAF 真机读 0 但灯是亮的） |
| 备份配置 | `cli.py dump --addr 0 --len 0x100` | **真机验证通过** |

## 还没被真机验证的

见 `docs/unknowns.md`，摘要：

1. 线上模式字节 → UI 模式的反向映射（线上 7 有双义）
2. EE `0x60` 那 12 条记录逐条语义（推断是按键映射）
3. EE `0xAF` 的语义（真机读 0，但灯亮着，0 显然不是"关灯"）
4. DPI 表的 EEPROM 地址（`0x0C` 已被真机 dump 否定）
5. EE `0x04` 亮度档与 UI 档位的关系（真机读 3，Cfg.ini 写 10）
6. 蓝牙下的 HID 集合布局与报表长度
7. 命令 `0x09` 的语义
8. 电量轮询间隔
9. 休眠时 `0x04` 是否真的返回接收器缓存值

## 下一步最省事的验证路径

```bash
# 本机 Python：D:\miniforge\envs\vgn\python.exe（已装 hidapi）

# 1) 只读全套（无风险，会重写 evidence/readonly-probe.log）
python tests/probe_readonly.py

# 2) 离线回归
python tests/test_frames.py          # 帧编码
python tests/test_readonly_real.py   # 真机帧重放，13 项

# 3) 模拟器对拍（需要 unicorn + pefile）
python 3_emu/verify_all.py
python tests/test_oracle.py
```

**鼠标休眠时**：`0x08` 完全静默（重试无用），先动一下鼠标；或
`python code/cli.py light --wait 60` 自动等唤醒。

**要验证 DPI 表地址**（unknowns 第 4 条）：

```bash
python code/cli.py dump --addr 0 --len 0x100 --out a.bin
# 只用官方驱动改一档 DPI（不要用本库写，地址未知）
python code/cli.py dump --addr 0 --len 0x100 --out b.bin
# 逐字节 diff，变化的 4 字节就是某一档 DPI
```

**要验证 EE 0xAF 语义**（unknowns 第 3 条）：先用官方驱动改一次"灯光开关"，
dump 前后 diff，确认哪个地址真的变了，再决定 `set_led_onoff()` 是否可信。

## 复用这个工件包做别的事

* **加新命令**：改 `code/dareu950.py` 的 `CMD_*`，用 `make_command()` 组帧；
  用 `3_emu/harness.py` 的 `Harness` 模拟对应厂商函数确认字节。
* **移植到别的语言**：协议只有三个函数（`build_frame`/`make_eeprom_write`/
  `encode_led_table`）+ 两个通道选择，照抄即可，`docs/protocol.md` 有完整字节布局。
* **支持同系列其它型号**：改 `Cfg.ini` 里的 VID/PID + 设备名，EEPROM 地图
  大概率不同，需要按同法重新逆向 —— `docs/reverse-notes.md` 有关键函数地图。
* **继续挖**：`3_emu/harness.py` 已把 OemDrv 跑在 unicorn 里，
  任何函数都能直接 `call(addr, args, ecx=...)` 抓副作用。

## 工件清单

```
docs/            9 篇文档（结论 + 证据 + 未知项 + 交接）
code/            dareu950.py（协议库）、cli.py（命令行，默认只读）
tests/           test_frames.py、test_readonly_real.py、test_oracle.py、probe_readonly.py
evidence/        frames.md、readonly-probe.log、eeprom_readonly.bin、
                 verify.log、oracle.log、disasm/
3_emu/           harness.py（unicorn 模拟器）、emu2.py、verify_all.py、t*.py（实验脚本）
0_extract/       官方安装包解包产物
1_recon/         字符串与 RTTI 提取
2_static/        全量反汇编 oem_text.asm（515k 行）与 r2 工程
```

## 路径约定

所有脚本都用 `os.path.dirname(os.path.abspath(__file__))` 定位自己，
不再有 `/root/deepseek/...` 这类硬编码绝对路径，可在任意目录拷走运行。

