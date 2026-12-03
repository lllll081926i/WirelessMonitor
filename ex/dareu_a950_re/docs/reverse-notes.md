# 逆向过程笔记

## 样本

```
文件   Dareu A950 Setup v1.0  20220318.exe
大小   1,535,981
SHA256 e748de80df25b14f4d2bb4fdaf5b8b83ff1de8ba47e8a7b7373ab4678a891f42
类型   PE32 i386，Inno Setup 5.3.3 (u)，时间戳 1250364572 (2009-08-16)
```

解包：`innoextract -e -d 0_extract sample.exe`

产出：

```
app/OemDrv.exe      2.1 MB  MFC 9.0 (VS2008) 主程序 —— 全部协议在这里
app/InitSetup.dll    56 KB  Inno 安装脚本 DLL
app/uninstall.dll    24 KB  卸载
app/Cfg.ini          4 KB   设备/界面配置（VID/PID/DPI/LED 参数）
app/{sc,en}/text.xml        界面文案（灯光模式名等）
app/skins/**                PNG 皮肤
```

## 关键函数地图

| 地址 | 作用 |
|---|---|
| `0x449630` | **组帧**：report id 0x08 + payload + `0x55-sum` 校验 |
| `0x447BE0` | **GetData**：等应答，`(cmd, out16)`，返回 1/0xFFFFFFFF |
| `0x4485A0` | **SendCMD**：`(nCmdID, bData)`，组帧后 `HidD_SetFeature` |
| `0x448840` | CmdA：`(cmd, out)` 通用查询 |
| `0x448710` | TellDrvStatus：`SendCMD(2, ...)` |
| `0x449520` | **GetPower**：`(this, &power, &charging)` → 命令 0x04 |
| `0x448A50` | **WriteEEPROM**：`(this, addr, buf) ecx=chunk edx=len` → 命令 0x07 |
| `0x448DB0` | ReadEEPROM：命令 0x08 |
| `0x448F20` | 写 8 分区 RGB 表（EE 0x2C） |
| `0x449280` | 写 16 分区 RGB 表（EE 0x60）—— **[真机] 否定**：EE 0x60 实测是 12 条按键映射记录 |
| `0x449040` | 写 DPI 表（EE 0x0C） |
| `0x4493C0` | 写报告率（0x125/0x250/0x500/0x1000 → 8/4/2/1） |
| `0x40FAD0` | **ApplyProfile**：总提交入口，按位掩码逐条写 |
| `0x40C3F0` | FindDev：枚举 HID，匹配 VID/PID |
| `0x4359D0` | 设备热插拔回调 + IN/OUT collection 判别 |
| `0x447A50` | 接收回调：把 16 字节应答塞进队列 |
| `0x447CE0` | ServiceThread：`ReadFile` 循环 |
| `0x433720` | 界面刷新电量 |

## 校验和的推导

一开始按“校验 = 0x55 - sum(payload[1..15])”猜，结果全错。
后来用 unicorn 直接跑 `0x449630`，得到：

```
payload []   -> 08 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 4D
```

`0x55 - 0x08 = 0x4D`，说明求和范围含 report id 本身（即 frame[0..15]）。
反汇编确认：`mov byte [edi], 8` 之后才进入求和循环，且指针是 `edi`（整帧缓冲）。

## 被“假象”骗过的三次

1. **清零循环**：`0x4497F0` 是清空接收队列（遍历链表并 free），
   不是 CRC 初始化。模拟时必须 stub 掉，否则会解引用未初始化的堆。
2. **锁对象**：`this+0x440` 是个 vtable 对象，`[+0x0C]` 是 lock、
   `[+0x14]` 是 unlock，都是 thiscall + `ret 4`。stub 成 `xor eax,eax; ret 4`
   才能通过；写成 `ret` 会破坏栈。
3. **“应答回填同一个 feature report”**（真机阶段才发现）：
   `0x4483B0` 里的 `ReadFile(..., 0x11, ...)` 看着像从同一个句柄读，
   于是第一版库用 `dev.get_feature_report(0x08, 17)` 取答案，真机上永远拿到全零。
   实际是 **两个不同 HID 集合**（`0x7364` 记的 `Device IN` / `Device OUT`）：
   命令走 `usage_page 0xFF02` 的 Feature，应答走 `usage_page 0xFF01` 的 Input，
   而且上行 report id 是 `0x09` 而非 `0x08`。
   同一阶段还修正了另外两处：EEPROM 单包读上限是 10（原以为是 16），
   以及 EE `0x60` 不是 16 分区色表而是 `KM=12` 条按键映射。

## 工具链

```bash
innoextract          # 解包 Inno Setup
radare2              # 反汇编 / 交叉引用
angr                 # 局部函数反编译（dec3.py）
unicorn              # 指令级模拟（3_emu/harness.py）
pefile               # PE 结构 / 资源 / .data 原值
```

`3_emu/harness.py` 是核心：把 OemDrv 的镜像按 section 映射进 unicorn，
所有 import 换成一字节 `ret` stub，再单独 hook 掉
`GetData`/`SendCMD`/`clear-queue`，就能“跑厂商自己的函数”而不需要真设备。
