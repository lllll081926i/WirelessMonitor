# 15 · 实测复盘：weisheng(S99) 踩坑记录与文档勘误

> 本篇只记录**真实设备实测过程**与由此发现的**仓库既有问题**。
> 全部结论来自 2026-02 在 VGN S99（`320F:5055` 有线 / `320F:5088` 2.4G）上的只读与写入实验，
> 命令与输出可复现：`tools/vgn_probe_ws.py`（全只读）、`tools/vgn_repair_ws.py`（写入，带回读校验）。
>
> **本篇不是调灯教程**。要调灯请读 `05_灯光控制.md` / `07_键盘灯效与逐键自定义.md`。

---

## 0. 一句话结论

仓库的**协议帧构造正确**，但**传输层与字段偏移有 6 处硬错误**，导致开箱即用时电量读不到、灯效读不出、写入会静默损坏设备配置。
其中“全 0 功能块被写进键盘”这一条会让设备灯效熄灭且 2.4G 通道失去响应，必须靠 `vgn_repair_ws.py --preset original` 才能恢复。

另外还有一个**极易误判的现象**：键盘 2.4G 休眠时所有命令都回 `04 00 00 FF …`，
与“配置写坏”的应答一模一样（见 §2.1）。不先排除休眠，会把正常设备当成砖。

---

## 1. 事故经过（可审计）

| 时间线 | 动作 | 结果 |
|---|---|---|
| 1 | 跑 `vgn_battery.py` | 7 条记录全失败：`read error` / `no battery report` |
| 2 | 修传输层后读电量 | 成功，`level=71` |
| 3 | 跑 `vgn_light.py --info` | 报 `index out of range` |
| 4 | 写一次性脚本做"备份→改灯→还原" | 还原阶段把 `00 00 …` 全 0 块写进设备 |
| 5 | 写后读回 | dongle 恒返回 `04 00 00 FF …`，键盘本体离线 |
| 6 | 用户插 USB-C 有线 | 有线通道 `320F:5055` 正常应答，键盘可打字 |
| 7 | `vgn_repair_ws.py --preset original` 写回 | 48 字节逐字节一致，灯效/休眠档/回报率恢复 |
| 8 | 用户切回 2.4G | `320F:5088` 可读可写，功能块与故障前完全一致 |

**事故根因**：临时脚本读取功能块时把"超时无响应"当成"读到全 0 字节"，随后用这份全 0 数据执行"还原"。
**放大因素**：`tools/vgn_light.py` 的原始 `do_ws` 存在同样的缺陷（不校验短帧、写入后不回读），任何人跑 `--info` 或调灯都可能复现。

---

## 2. 键盘被写坏后是什么样子（故障指纹）

必须能认出这个状态，才知道要不要救：

```text
读功能块  → 00 00 00 00 …（前 24 字节全 0）
             FF FF FF FF …（后 24 字节全 FF）
读电量    → 失败
发任何命令 → 04 00 00 FF xx xx ...   ← d[3] == 0xFF 是固件/dongle 的"命令失败"码
```

关键判据：**`d[3] == 0xFF`**。正常情况下 `d[3]` 是参数（如电量帧的 `06`），一旦变成 `FF` 说明设备侧已拒绝执行。

### 2.1 重要前提：`0xFF` 有两种含义，别误判

实测发现 `0xFF` **不只表示“配置被写坏”**，键盘 2.4G 休眠时也会这样：

```text
键盘休眠（未按键约 1~2 分钟后）
  04 00 00 FF 06 00 00 00 …    ← 全部命令都回 0xFF
按一下键盘任意键后重试
  04 00 00 1A 06 00 00 00 4A 00 00 00    ← 立即恢复正常
```

判定流程必须是：

1. 先按一下键盘按键（或插 USB-C），再重试；
2. 重试后仍 `0xFF`，读功能块看是否全 `00…00 FF…FF`；
3. 只有同时满足“按键后仍 `0xFF`”+“功能块非法”才是真故障。

本次事故后曾出现一次“全部 0xFF”的假警报，按键盘后立即恢复正常，属于正常的休眠行为。
启动时应预期：**连续轮询（间隔 < 2 s）会保持唤醒，单次冷读可能吃到一个 `0xFF`**。

三处非法值会导致该家族设备异常：

| 偏移 | 字段 | 非法值 | 后果 |
|---|---|---|---|
| `[13..14]` | `dormancy` | `[0,0]` | 休眠档非法，客户端 `fc.DormancyTimeArr.findIndex` 返回 -1 |
| `[22]` | `report_rate` | `0` | 回报率非法 |
| `[1]` | `mode` | `0` | 灯效关闭（该家族 `20` 才是关灯的表示） |

---

## 3. 实测：电量到底怎么读（含反证）

### 3.1 正确的帧与字段

```text
请求（Output Report，reportId = 4）
  04 | 00 00 1A 06 00 00 00
       └ 7 字节命令：[0]=0 [1]=0 [2]=26(GetBatterLevel) [3]=6 [4]=0 [5]=0 [6]=0

响应（hidapi 读到，含 reportId）
  04 00 00 1A 06 00 00 00 4F 00 00 00 ...
   │  │  │  │  │  │  │  │  └── 电量 = 79
   │  │  │  │  │  │  │  └───── 恒为 0（不是电量）
   │  │  │  │  └──┴──┴──────── 请求回显
   │  └──┴──┴────────────────── 全 0
   └─────────────────────────── reportId
```

- **电量位置**：hidapi 原始帧 `raw[8]`；跳过 reportId 后 `d[7]`；二者等价。
- **命令回显位置**：`raw[3]`（= 跳过 reportId 后的 `d[2]`），值 `0x1A = 26`。

### 3.2 实测数据（2026-02，S99 2.4G）

| 采样 | 值 |
|---|---|
| 连读 10 次（同一秒） | 完全相同，无抖动（本轮 `74`） |
| 每 5 秒 × 3 | `79 → 79 → 78` / `74 → 74 → 74` |
| 全程观察 | `90`（插线） → `79` → `74` → `73`（拔线后持续放电） |
| 0..100 合法性 | 通过 |

说明：

- **同一秒内连读 10 次必是同一值**，可作为“是否真的在读设备”的判据；如果每次都不同，说明读到了错位字节。
- 百分比会缓慢下降，说明这是**真实电量**而非固定值或占位值。
- 插 USB-C 时读数偏高（90），符合“边充边用”的电压抬升；但该家族**无充电位字段**，无法从协议层确认“正在充电”。

### 3.3 反证（证明旧实现必然失败）

| 旧实现写法 | 实测 | 结论 |
|---|---|---|
| `r[2] == 0x1A` 才认为收到电量帧 | `r[2]` 恒为 `0x00` | **条件永远不成立** → 永远 `no battery report` |
| `level = r[7]` | `r[7]` 恒为 `0x00` | 即使取到也恒为 0% |

这两行就是 `docs/04` 第 8 节与 `01_概览与架构.md` 第 81 行的写法。它们是**直接照抄 JS** 得到的：
JS 的 `A = new Uint8Array(e.data.buffer)` 里 `e.data` **不含 reportId**，而 hidapi 的 `read()` **含**。
移植时少了这一步去头，就整体错位 1 字节。

---

## 4. 实测：这条通道是 Output Report，不是 Feature Report

`docs/05` 第 11 行把 `Wc`(reportId 4) 归入"特征报告 `sendFeatureReport`"，`docs/05` 3.2 与 `docs/07` 2 也写"feature report，520 字节"。**实测不成立**：

```text
get_feature_report(4) -> OSError: read error
get_feature_report(0) -> OSError: read error
sendReport(4, 7 字节) -> 正常应答
```

JS 侧证据（`raw/classes/web/Wc@110254.js:942`）：

```js
await this.device.sendReport(this.reportId, e);   // ← sendReport，不是 sendFeatureReport
```

JS 侧修正：客户端发的是 `Uint8Array([0,0,26,6,0,0,0])`，**7 字节**，不是 520 字节。
520 这个数字来自 `reportId 9` 的 **beiying** 家族（`io` 类），被误记到 weisheng 头上。

---

## 5. 实测：48 字节功能块的真实字段

S99 当前（=`mode` 设为关灯时）的功能块：

```text
00 14 03 03 00 00 6a ff 94 00 00 00 00 b4 00 ff ff ff 00 00 ff 00 01 00
00 00 00 00 00 00 04 02 ff 00 01 00 00 00 00 00 00 00 00 00 00 00 00 00
```

逐字节实测标注（`[i]=值`，仅列非零）：

| 偏移 | 值 | 含义 | 依据 |
|---|---|---|---|
| `[1]` | 20 | 主灯模式 | `closedLighting()` 写 20 = 关灯；灯效开时读回为具体模式号 |
| `[2]` | 3 | 亮度 | `setLightLuminance` |
| `[3]` | 3 | 速度字节（4 档 → 0..3） | `setLightSpeed` |
| `[6..8]` | `6A FF 94` | 主灯 RGB | `setLighting({color})` 写 `[6][7][8]` |
| `[13..14]` | `B4 00` | 休眠档 = 180 s | `DormancyTimeArr` 之一 |
| `[15..17]` | `FF FF FF` | 未定义，设备侧保持 | — |
| `[20]` | `FF` | 六键开关 | 客户端 `sixKey = (buff[20] == 0)` |
| `[22]` | 1 | 回报率 | `setReportingRate` |
| `[29]` | 4 | 侧灯亮度 | `setSidelightLuminance` |
| `[30]` | 2 | 侧灯速度 | `setSidelightSpeed` |
| `[31]` | `FF` | 侧灯幻彩 | `setSidelightChroma` |
| `[33]` | 1 | 扫描按键延迟 | `scanKeyDelay = (buff[33] != 0)` |

### 5.1 `docs/05` 3.2 字段表的两处错误

原文：

```text
functionBuff[23] = 冲击速率     ← 错，实为 [23]=0 / [24]=冲击延迟
functionBuff[24] = 冲击延迟     ← 与源码矛盾
```

源码（`raw/classes/web/Wc@110254.js`）：

```js
setImpactRate(e)   { this.functionInformationBuff[23] = e; }   // 262-266 行
setImpactDelay(e)  { this.functionInformationBuff[24] = e; }   // 268-272 行
```

→ `[23]` = 冲击速率，`[24]` = 冲击延迟。原文把 `[24]` 重复标注了。

### 5.2 字段表补全（`proto_ws.FUNC_LAYOUT` 已对齐源码）

源码里**实际被读写**的下标只有 `1..14`、`18..34`。`[15][16][17]` 与 `[0]`、`[35]` 之后**从不被客户端触碰**，
它们承载设备自身的状态（S99 上 `[15..17]` 恒为 `FF FF FF`）。改灯时**必须原样保留**这些字节，
只改白名单字段——这也解释了为什么不"整块随便填"。

---

## 6. 实测：mode 的取值域

| 值 | 含义 | 依据 |
|---|---|---|
| `1` | 常亮 | `data/light_modes_all.json` `rc` 表 |
| `2..19` | 呼吸 … 踏雪无痕 | 同上 |
| `19` | 客户端的"自定义逐键"判据 | `lightInfo.type = (buff[1] == 19) ? 'custom' : 'dynamic'` |
| **`20`** | **关灯** | `closedLighting()` 写 20；**不在 `rc` 表内** |

`data/light_modes_all.json` 的 `rc` 表只到 19，**缺 20**，导致 `proto_ws.MODES` 无法给出中文名（打印 `?`）。
`docs/05` 第 120 行的 `pc` 表同样只列到 18。二者都应补上 `20 = 关闭`（与 `proto_td` / `proto_kb_ry` 的表一致）。

---

## 7. 实测：collection 匹配（7 个里只有 1 个能说话）

同一个 dongle 在 hidapi 里暴露 7 个 collection：

```text
pid=5088 up=0x0001 u=6    if=1
pid=5088 up=0x0001 u=6    if=0
pid=5088 up=0x0001 u=128  if=1
pid=5088 up=0x000C u=1    if=1
pid=5088 up=0xFF1C u=146  if=1   ← 只有这个能收发厂商命令
pid=5088 up=0x0001 u=0    if=1
pid=5088 up=0x0001 u=2    if=1
```

`transport.list_devices()` 原实现只比对 `vendor_id`/`product_id`，于是把 7 个全返回，`--list` 打印 7 行重复设备，
读取时在错误集合上调用 `read()` 直接抛 `OSError: read error`。这就是最初"读电量 failed"的直接原因。

`docs/13` 第 7 节确实写了"要选正确的那一个 collection"，但 `tools/` 的实现没照做。

---

## 8. 仓库既有问题清单（本次全部实测确认）

状态含义：**已修** = 本次已改代码/数据；**已补充** = 只在文档里标注，代码未动；**待修** = 已定位但未动。

| # | 位置 | 问题 | 状态 |
|---|---|---|---|
| 1 | `tools/vgnhid/transport.py:13` | `list_devices()` 只按 VID/PID 匹配，返回 7 个无效集合 | **已修**（同时比对 usagePage/usage + 按 path 去重） |
| 2 | `tools/vgnhid/transport.py:67` | `read()`/`drain()` 遇 `OSError: read error` 直接崩 | **已修**（捕获后返回空 bytes） |
| 3 | `tools/vgn_battery.py:85` | weisheng 电量判据 `r[2]==0x1A` 恒不成立、取值 `r[7]` 恒为 0 | **已修**（改用 `proto_ws.parse_input()` 统一去头） |
| 4 | `tools/vgn_light.py:155` | `do_ws` 读功能块不校验短帧、写入后不回读 → 可静默写坏设备 | **已修**（`read_func_block()` 重试+校验，写入后逐字节回读） |
| 5 | `tools/vgnhid/devices.py:21` | `rongyuan` 映射到不存在的 `proto_ry`，正确是 `proto_kb_ry` | **已修** |
| 6 | `tools/vgnhid/devices.py:14-16,22-24` | `proto_jd`/`proto_bytech`/`proto_sparklink_*` 无实现文件，`protocol_for()` 会返回不存在的模块名 | **已加注释说明**（未实现，需按 `docs/04` 自查帧） |
| 7 | `docs/04` §8 | 电量字段写成 `A[7]`、判据 `A[2]==26`，未说明 WebHID 与 hidapi 的 1 字节差异 | **已修**（含实测帧） |
| 8 | `docs/05` L11 | 把 `Wc`(4) 归入 feature report 通道 | **已修** |
| 9 | `docs/05` §3.2 | 标题写“520 字节 feature”；`[23]`/`[24]` 字段名互换 | **已修**（标题+两行字段） |
| 10 | `docs/07` §2 | 写“HID：feature report，reportId=4，帧 520 字节” | **已修** |
| 11 | `docs/07` §7 | 表头写“每键字节 / 键数”，实际是“总字节 / 分块”，384/3=128 与 56 是不同维度 | **已修** |
| 12 | `data/light_modes_all.json` | `rc` 表缺 `20 = 关闭` | **已修**（追加），并同步 `proto_ws.MODES` |
| 13 | `data/battery_matrix.json` | `proto` 字段 3 处指向不存在的模块（`proto_jd`/`bytech_sdk`/`sparklink/sdk`） | **已加 `proto_note` 字段标注**“未实现” |
| 14 | `README.md:45` | 写“16 篇”，实际已是 18 篇（含本篇） | **已修** |
| 15 | `README.md:70-72` | 目录树列 `00_web/`、`02_extract/`、`03_app/`，实际均已删除 | **已修** |
| 16 | `README.md:86,89` | 用 `python3`（Windows 上不存在） | **已修** |
| 17 | `tools/extract_classes.py:25` | 读 `06_pretty/`，实际目录是 `raw/pretty/` | **已修**（含“源文件不存在時跳过”保护） |
| 18 | `tools/dump_frames.py:37` | 同上，且输出到不存在的 `05_output/` | **已修**（输出改 `data/`） |
| 19 | `tools/build_enums.py:2` | 同上，写 `05_output/enums.json`；`data/enums.json` 才是真产物 | **已修**（输出改 `data/`，缺源文件时明确报错） |
| 20 | `tools/vgn_light.py:127` | 提示“用 `tools/vgn_dump_func.py`”，该文件不存在 | **已修**（改为自述先读后写） |
| 20b | `docs/10:103` | 把 `extract_classes.py` 写成不存在的 `dump_classes.py` | **已修** |
| 21 | `docs/13` §7 / `docs/05` | 未提及 `d[3]==0xFF` 是固件失败码，排障时无从下手 | **已补充**（本篇 §2） |
| 22 | `tools/` | 无任何“写入前备份 / 写入后校验”的强制约束 | **已补充** `vgn_repair_ws.py` + `vgn_probe_ws.py` |
| 23 | `tools/repro_all.sh` | 生成到 `06_pretty`/`05_output`/`07_classes`，与仓库实际布局不一致 | **已修**（统一为 `raw/pretty` + `data/`） |
| 24 | 文档与实测 | 未区分“休眠回 `0xFF`”与“配置损坏回 `0xFF`”，容易误判为设备损坏 | **本篇 §2.1 补充** |

---

## 9. 逐条勘误（可直接替换的原文）

### 9.1 `docs/04` §8 `Wc`（weisheng，reportId 4）

原文：

```js
sendBuffer([0,0,26,6,0,0,0])          // GetBatterLevel
// 输入报告 A[2]==26 → battery = A[7..] 首字节
```

应改为：

```js
// 通道：Output Report（sendReport），reportId = 4，帧长 7 字节
sendReport(4, [0,0,26,6,0,0,0])       // GetBatterLevel
// 输入报告（WebHID，A 不含 reportId）: A[2]==26 → battery = A[7]
// 输入报告（hidapi，raw 含 reportId）: raw[3]==26 → battery = raw[8]
```

实测原始帧：`04 00 00 1A 06 00 00 00 4F 00 00 00` → 电量 79。

### 9.2 `docs/05` 第 11 行（通道分类表）

`Wc`(4) 应从"特征报告"行移到"输出报告"行：

```text
| 输出报告 sendReport(rid, buf) | 普通命令下发 | da(8) fr(179/181) Wr(160) od(0) mn(0) Td(240) io(9) co(19) Wc(4) |
| 特征报告 sendFeatureReport(rid, buf) | 键盘类的"命令+数据"走 feature | uc(0) ng(0) Td(240，两种都用) |
```

### 9.3 `docs/05` §3.2 标题与字段

- 标题：`### 3.2 Wc（weisheng，reportId 4，520 字节 feature）`
  → `### 3.2 Wc（weisheng，reportId 4，Output Report，7 字节命令 / 48 字节功能块）`
- 字段：

```text
functionBuff[23] = 冲击速率        （原文写作 [24]）
functionBuff[24] = 冲击延迟        （原文缺失）
```

### 9.4 `docs/07` §2 首行

- 原文：`- HID：feature report，reportId = 4，帧 520 字节`
  → `- HID：Output Report（sendReport），reportId = 4，命令帧 7 字节；功能块 48 字节；逐键 384 字节`

### 9.5 `docs/07` §7 表头

- 原文列名：`| 家族 | 缓冲区 | 每键字节 | 键数 | 分块 |`
  → `| 家族 | 缓冲区总字节 | 每键字节 | 键数 | 分块（每包字节） |`
  （384 / 3 = 128 键是推算值；56 是每包字节数，与键数无关。）

### 9.6 `data/light_modes_all.json` `rc` 表补一项

```json
{"value": 20, "key": "close", "zh": "关闭"}
```

依据：`closedLighting()` 写 `functionInformationBuff[1] = 20`。同为 `proto_ws.MODES`、`docs/05` L120 `pc` 表也应补 `20=关闭`。

### 9.7 `README.md`

- L45：`docs/` 实际 17 篇（本仓库当前文件数）。
- L70-72：`00_web/`、`01_installer/`、`02_extract/`、`03_app/` 已不存在，保留会误导读者去删不存在的目录。
- L86/L89：`python3` → 平台中立写法（Windows 用 `python`，conda 用 `conda run -n vgn python`）。

### 9.8 `tools/` 三个逆向脚本的路径

| 文件 | 现在读 | 实际路径 |
|---|---|---|
| `extract_classes.py:25` | `06_pretty/web_index.pretty.js` | `raw/pretty/`（且本仓库该文件已不在） |
| `dump_frames.py:37` | 同上，输出 `05_output/` | 输出应 `data/` |
| `build_enums.py:2` | 同上，输出 `05_output/enums.json` | 输出应 `data/enums.json` |

`repro_all.sh` 生成的目录名（`06_pretty`/`05_output`/`07_classes`）与仓库现有布局（`raw/pretty`、`raw/classes`、`data/`）不一致，
说明脚本是更早一版布局的遗留。当前 `data/*.json` 是历史产物，**不能**靠现有脚本重新生成。

---

## 10. 只读诊断工具（本次新增，安全）

```powershell
cd D:\xia\vgn\tools
conda run -n vgn python vgn_probe_ws.py
```

只发送 `GetBatterLevel(26)` / `GetVersion(3)` / `GetFunctionInformation(5)` / `GetCustomLightEffect(10)`，
**不发任何 Set/Write 命令**。输出覆盖：

1. collection 枚举（证明 7 选 1）
2. 电量连读 10 次 + 间隔采样 + 旧实现反证
3. 固件版本两包
4. 48 字节功能块逐字节标注
5. 384 字节逐键灯效缓冲
6. feature 通道反证

---

## 11. 写入工具的安全约束（本次新增）

`tools/vgn_repair_ws.py` 是仓库里**第一个**把"写入安全"做成硬约束的工具：

| 约束 | 实现 |
|---|---|
| 没有可靠输入就不写 | 只接受 `--preset`（内置的故障前实测值）或显式 96 位十六进制 |
| 写完必须回读 | 逐字节比对，差异即列出偏移并重试，3 轮仍不一致则报错退出 |
| 错误不当数据 | 读到 `d[3]==0xFF` 或超时一律抛异常，**绝不返回 0 填充** |
| 优先有线通道 | 先找 `0x5055`（本体），再找 `0x5088`（dongle），降低无线丢包风险 |
| 恢复出厂需显式声明 | `--factory` 独立动作，会重置按键/宏，帮助文本已注明 |

### 11.1 救命流程（键盘被写坏时）

```powershell
# 1) 插 USB-C 数据线（有线通道最可靠）
# 2) 只读确认故障指纹
conda run -n vgn python vgn_repair_ws.py --read      # 期望看到 00...00 FF...FF
# 3) 写回已知正确值
conda run -n vgn python vgn_repair_ws.py --preset original
# 4) 再读一次确认 48 字节一致
conda run -n vgn python vgn_repair_ws.py --read
```

`--preset original` 的内置值就是本篇第 5 节那份实测字节，`mode=20`（保持灯效关闭）。
若想肉眼确认键盘已活，用 `--preset on`（`mode=1` 常亮）。

---

## 12. 复现本次全部结论

```powershell
cd D:\xia\vgn\tools

# conda 环境（Python 3.12 + hidapi 0.15.0）
conda run -n vgn python selftest.py          # 31 项协议自检，无需设备
conda run -n vgn python vgn_battery.py --list
conda run -n vgn python vgn_battery.py
conda run -n vgn python vgn_light.py --info
conda run -n vgn python vgn_probe_ws.py      # 本篇第 3/5/7 节数据来源
```

---

## 13. 仍未解决 / 未验证的项

诚实标注，避免后续误信：

| 项 | 状态 |
|---|---|
| **休眠时统一回 `0xFF`** | 已实测确认：键盘 2.4G 休眠时所有命令均回 `04 00 00 FF …`，按键后立即恢复。读取工具必须先唤醒再判故障 |
| `proto_jd`（vgn-ry-mouse）、`proto_bytech`（vgn-byMs）、`proto_sparklink_*`（flash75/flashextreme/bykeyboard） | **无实现模块**。`docs/04`/`docs/05` 有帧描述，但本仓库无法直接收发 |
| S99 侧灯是否真存在 | 功能块 `[26][29..32]` 有值（`[29]=4 [30]=2 [31]=FF`），但未在有线/无线下做视觉确认 |
| 逐键灯效 384 字节 | 读到 `11/384` 个非零字节（位于 `[224..231]`），未确定是否为默认图案残留 |
| 电量百分比算法 | 该家族只回整数百分比，**无电压字段**。`docs/04` 第 1 节的电压查表只适用于 `da` 家族 |
| 充电状态 | 该家族电量帧不含充电位（`raw[9]` 恒 0）。插线时读数偏高（90→91）是间接迹象，非协议字段 |
| `mode=20` 与其他型号（V98Pro/VXE75/N75 PRO）是否通用 | 仅 S99 实测；同家族共用 `Wc` 类，推断通用但未验证 |
