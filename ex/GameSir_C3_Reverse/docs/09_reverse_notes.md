# 09 · 逆向过程与证据链

> 本文记录"结论是怎么来的"，方便你复核、也方便将来 1.18 版本出来后快速定位差异。

---

## 1. 样本

| 项 | 值 |
|---|---|
| 文件名 | `GameSir Connect Setup 1.17.5.exe` |
| 大小 | 149,833,056 字节 |
| SHA-256 | `8505c9022920a6f6572443995c0329b5c3e336d4a8ee64fe6e5c5c389d5cb26a` |
| 类型 | PE32 GUI，NSIS 自解压安装包 |
| 打包链 | NSIS → `$PLUGINSDIR/app-32.7z` → Electron `resources/app.asar` |

---

## 2. 解包步骤（可复现）

```bash
# 1. NSIS 外层
7z x -y -oextracted "GameSirConnect_1.17.5.exe"

# 2. 内层 7z（Electron 应用目录）
7z x -y -oextracted/app 'extracted/$PLUGINSDIR/app-32.7z'

# 3. Electron asar（用仓库自带脚本）
python3 tools/asar_extract.py \
    extracted/app/resources/app.asar \
    extracted/asar
```

`tools/asar_extract.py` 是纯 Python 的 asar 解析器（asar 头是 16 字节 + JSON 目录树 + 顺序拼接的文件体），
不依赖 `npm i -g asar`。

解包后关键产物：

| 路径 | 大小 | 说明 |
|---|---|---|
| `extracted/asar/dist/electron/main.js` | 1.2 MB | **主进程全部逻辑**（压缩成单行 webpack bundle）——协议就在这里 |
| `extracted/asar/dist/electron/renderer.js` | 6.4 MB | 界面（Vue），含 i18n 文案 |
| `extracted/app/resources/dfu/*.dll` | 83 MB | 固件升级与老机型 FFI 库 |
| `extracted/app/resources/dfu/gs_pc3.h` | 25 KB | **厂商固件协议头文件（源码级！）** |
| `extracted/app/resources/dfu/packages/*.ufw` | — | 固件包（AES 加密，未解） |

> 意外收获：`dfu/` 目录里带了若干 `.ts` 源码（`index.ts`、`fwDownloader.ts`、`uDiskDfuUtil.ts`）
> 和 `gs_pc3.h`。这些是开发时误打包进来的，属**源码级证据**。

---

## 3. 定位过程

### 3.1 从关键字切入

```bash
npx js-beautify -o main.beauty.js main.js       # 单行 → 5.2 万行可读
grep -n "batteryLevel" main.beauty.js            # 20+ 命中
grep -n "batteryPollTimer\|batteryPollInFlight"  # 定位到轮询实现
```

`batteryPollTimer = setInterval(..., 6e4)` → 找到 `pollBattery()` → 它调 `e.getBaseInfo()`。

### 3.2 顺着调用链往下

```
C3Proxy.pollBattery()                       (main.js:27894)
  └── protocol.getBaseInfo()                (main.js:26449)
        └── request(C3_COMMAND.BaseInfo=0x20, C3_ACTION.Query=0, encodeBaseInfoRequest())
              └── channel.request() → writeFrame(0x20, 0, [])
                    └── hid.write([0, ...encodeFrame(...)])   ← 65 字节，report id 0
        └── decodeBaseInfo(resp.data)        (main.js:16775)
              └── battery: u(t, 18)           ← 电量偏移 18
```

### 3.3 枚举与常量提取

`main.js` 是 webpack bundle，模块用数字 id。C3 相关的三个关键模块：

| 模块 id | 内容 | 抽取到 |
|---|---|---|
| `r(48)` | `C3_COMMAND` / `C3_ACTION` / `C3_LIGHT_MODE` / `C3_KEY_ID` / `C3_FRAME_LENGTH` | `evidence/01_c3_enums.js` |
| `r(202)` | 帧编解码 + 全部载荷编解码 | `evidence/02_c3_codec.js` |
| `r(203)` | `HidRequestChannel`（发送/匹配/超时） | `evidence/04_hid_channel.js` |
| `r(334)` | `C3Protocol` 类 | `evidence/03_c3_protocol_class.js` |
| `r(201)` | `createC3DeviceConfig`（pid/usagePage/HandleByDll） | `evidence/06_c3_device_config.js` |
| `r(150)` | `lightingFeature`（UI↔协议映射） | `evidence/05_lighting_feature.js` |

抽取方式：按行号区间从 `main.beauty.js` 切出（区间写在每份 evidence 文件开头注释里）。

### 3.4 交叉验证：设备匹配三元组

`main.js` 给出 `ConfigModeVid=13623, ConfigModePid=4333/4335, UsagePage=65402`。

但 JS 只是"配置表"，真正的打开动作在 DLL 里。于是反汇编
`sapjoyuniapis_t4n2_x86_v2609081/sapjoyuniapis.dll` 的 `C3_Execute`：

```
0x100331f3   push 0x10ed              ; 4333
0x100331f8   push 0x3537              ; 13623
0x100331fd   call fcn.10061640        ; 按 vid/pid 找设备
0x1003320b   mov edx, 0xff7a          ; 65402
0x10033210   cmp word [ecx+0x18], dx  ; 比对 usagePage
0x10033216   mov ecx, [ecx+0x20]      ; 链表 next
0x10033219   test ecx, ecx
0x1003321b   jne 0x10033210           ; 遍历
```

**JS 与 DLL 完全一致** → 设备匹配结论可信。

再用脚本扫描 DLL 里所有 `push <pid>; push 0x3537; push 0xFF7A` 三元组，得到完整机型表（见 `05_device_table.md` 第 4 节）。

### 3.5 交叉验证：帧格式

DLL 里 `fcn.10032890`（C3 写帧 + 校验）的 SSE 优化版累加和：

```
0x1003290c   lea edx, [edi - 1]        ; length - 1
0x10032911   ...
0x10032930   movups xmm0, [ecx + eax]  ; 批量读 16 字节
0x10032934   paddb  xmm1, xmm0         ; 逐字节相加（不处理进位）
...
0x1003297c   movd   ecx, xmm1          ; 取低 32 位
0x100329cc   mov byte [ebp + edi - 0x51], cl   ; 存到 frame[length-1]
```

`paddb` = **byte-wise add without carry**，即"逐字节累加，每字节独立取模 256"，
最后取最低字节 —— 与 JS 的 `o = 255 & (o + i[e])` 语义**完全等价**。
这是"校验算法是简单累加和"的第二重证据。

---

## 4. 我特意确认过的 4 个易错点

### 4.1 电量偏移到底是 18 还是别的？

`decodeBaseInfo` 里 `battery: u(t, 18)`，`u` 是 `readUInt8(buf, offset)`，
传进来的是 `e.data`（已经 `slice(3, length-1)` 过的载荷）。
→ **载荷偏移 18**，对应整帧偏移 `3 + 18 = 21`。

我在 `docs/02_battery.md` 里同时写了这两个数，并用单测 `test_battery_offset_is_18` 钉住。

### 4.2 report id 到底要不要

`writeFrame` 里 `this.hid.write([0, ...Array.from(a)])` —— **明确写了 0 在前**。
而 `decodeFrame` 里有 `stripReportId`，说明**读方向**可能有也可能没有。
→ 写：一定加；读：用"首字节 0 + 次字节是已知 cmd"判据自动处理。

### 4.3 长度字段是"载荷+4"还是"整帧长"

`encodeFrame`: `n = a.length + 4`，`i[2] = n`。
`decodeFrame`: `data: t.slice(3, r - 1)` —— 说明 `r` 是"到校验位为止的长度"。
→ `length = 载荷 + 4`，校验位在 `frame[length-1]`。
但 `0xF4` 例外（`length` 就是 38 = 整帧长），因为它不走标准解析分支。

### 4.4 灯效模式有两套值

`lightingFeature` 里同时定义了两套枚举（UI 层 `c` 和协议层 `C3_LIGHT_MODE`），
并显式维护双向映射表 `f` 和 `p`。
→ 我见过的绝大多数第三方实现错在这里。文档 `04_lighting.md` 第 3 节单独列表。

---

## 5. 我尝试过但没成功/没必要的路

| 尝试 | 结果 | 说明 |
|---|---|---|
| 在 `renderer.js` 里找电量逻辑 | 只有显示层 | 数据由主进程 IPC 推过来 |
| 找 BLE/GATT 代码 | 完全没有 | `grep noble/0x180F/0x2A19` 全 0；官方不支持蓝牙配置 |
| 解密 `.ufw` 固件包 | 未成功 | AES，且密钥不在包里（应该在 DLL 或服务端）；对读电量无用，未继续 |
| 反汇编 `mod_t3xs.dll` 的 `GameSir_GetBatteryInfo` | 只看到日志字符串和结构体拷贝，没有新信息 | 该 DLL 服务 T3XS，协议不同 |
| 从 `sapjoyuniapis_x86_v1.0.16.dll` 找 C3 帧 | 没有 C3_Execute 导出 | 这是老版本 DLL，C3 支持在 `_t4n2_` 系列里 |

---

## 6. 如何复现我的结论（5 分钟）

```bash
# 0. 准备（解包一次即可）
7z x -y -oextracted "GameSir Connect Setup 1.17.5.exe"
7z x -y -oextracted/app 'extracted/$PLUGINSDIR/app-32.7z'
python3 tools/asar_extract.py extracted/app/resources/app.asar extracted/asar

# 1. 美化
cd extracted/asar/dist/electron
npx js-beautify --indent-size 1 -o /tmp/main.beauty.js main.js

# 2. 看枚举
grep -n "C3_COMMAND = " -A 30 /tmp/main.beauty.js | head -35

# 3. 看帧编解码
grep -n "function m(e, t, r = \[\])" -A 14 /tmp/main.beauty.js

# 4. 看电量
grep -n "battery: u(t, 18)" -B 20 /tmp/main.beauty.js

# 5. 看写入（report id）
grep -n "this.hid.write(\[0, ...Array.from" -B 3 /tmp/main.beauty.js
```

---

## 7. 版本升级时的差异定位清单

将来出新版（如 1.18），按这个顺序比：

1. `C3_FRAME_LENGTH` 是否还是 64 → `grep "C3_FRAME_LENGTH ="`
2. `C3_COMMAND` 枚举是否新增/改号 → `grep "BaseInfo: "`
3. `decodeBaseInfo` 的 `battery: u(t, N)` 的 N 是否变了
4. `encodeFrame` 的 `n = a.length + 4` 是否变了
5. `writeFrame` 的 `[0, ...]` 前缀是否还在
6. 设备表 `ConfigModePid` 是否有新值
7. `C3_LIGHT_MODE` 与 UI 映射表是否新增模式

任何一项变了，本文档对应章节就要更新；用 `tests/test_protocol.py` 快速回归。

---

## 8. 证据文件清单

| 文件 | 内容 | 提取位置（beautified 行走号） |
|---|---|---|
| `01_c3_enums.js` | 指令/动作/灯效/按键 ID 枚举 | 5205–5330 |
| `02_c3_codec.js` | 帧编解码 + 全部载荷编解码 | 16640–17240 |
| `03_c3_protocol_class.js` | `C3Protocol` 类（含 `getBaseInfo`/`getLight`） | 26310–26460 |
| `04_hid_channel.js` | `HidRequestChannel`（65 字节写、请求匹配、超时） | 17280–17400 |
| `05_lighting_feature.js` | UI↔协议灯效映射、`lightingFeature.write` | 12999–13110 |
| `06_c3_device_config.js` | `createC3DeviceConfig`（pid/usagePage） | 16524–16645 |
| `07_c3_dll_macro.js` | C3 宏录制走 DLL 的桥接逻辑 | 16330–16390 |
| `08_gs_pc3_firmware_protocol.h` | 厂商固件协议头（源码） | `app/resources/dfu/gs_pc3.h` |
| `09_c3_proxy_battery_poll.js` | `startBatteryPolling`/`pollBattery`/`loadProfile` | 27820–27960 |
| `10_reference_frames.txt` | 官方 JS 编码器跑出的标准报文 | 由 `refvec.js` 生成 |

> `refvec.js`（生成 10 号文件的小脚本）是用官方 `encodeFrame`/`decodeBaseInfo` 逻辑
> 一比一移植到 Node 的，输出即"官方实现会发什么"，用作 Python 侧的黄金向量。
