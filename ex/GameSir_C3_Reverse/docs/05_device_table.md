# 05 · 设备表：VID / PID / usagePage

> 依据两处硬证据：
> 1. `main.js` 设备配置表的 `ConfigModeVid / ConfigModePid / UsagePage / HandleByDll` 字段；
> 2. `sapjoyuniapis.dll` 反汇编里 `push <pid>; push 0x3537; push 0xFF7A` 的三元组。
> 两条证据互相印证，见第 4 节。

---

## 1. 厂商 ID

| 项 | 值 | 说明 |
|---|---|---|
| GameSir VID | `0x3537` | 十进制 13623。main.js 里写作 `le = 13623` / `ConfigModeVid: 13623` |

另外两个 VID 出现在"用 USB 插入数据线发命令"的广播逻辑里（`d = [13623, 1356, 1406]`），
那是给键盘类设备发 XInput 初始化包用的，**与读电量无关**。

---

## 2. C3 / N3S（本协议家族）

| 型号 | 连接 | PID | 十进制 | usagePage | usage | HandleByDll |
|---|---|---|---|---|---|---|
| C3 (CYCLONE 3) | USB 有线 | `0x10ED` | 4333 | `0xFF7A` (65402) | `0x0001` | false |
| C3 (CYCLONE 3) | 2.4G 接收器 | `0x10EF` | 4335 | `0xFF7A` (65402) | `0x0001` | false |
| N3S | USB 有线 | `0x10E8` | 4328 | `0xFF7A` (65402) | `0x0001` | false |
| N3S | 2.4G 接收器 | `0x10E9` | 4329 | `0xFF7A` (65402) | `0x0001` | false |

**`HandleByDll: false`** 是关键 —— 表示这些机型**不经过 DLL**，由 JS 直接收发 64 字节帧。
这正是本协议文档适用的范围。

原文（`createC3DeviceConfig`）：

```js
Modes: [{
  Mode: p,                                    // "Wired" / "Wireless"
  AssetsFolder: e.assetsFolder || "C3/gray",
  ConfigModeVid: void 0 === e.vid ? 13623 : e.vid,
  ConfigModePid: f,                           // ← pid
  UsagePage: 65402,                           // ← 0xFF7A
  GamepadUsagePage: -1,
  HandleByDll: !1                             // ← 纯 HID
}]
```

---

## 3. 其它 GameSir 机型（**不走本协议**，仅供识别）

这些机型走 `sapjoyuniapis*.dll` 的 SAPJoy 接口（`HandleByDll: true`），
指令集是 `evidence/08_gs_pc3_firmware_protocol.h` 里那套 `GS_CMD_*`，
**帧格式与本协议无关**。列在这里是为了让你在枚举时能认出"这是别的型号"，别误发 0x20 帧。

下表 `main.js` 设备表原文（`UsagePage` 是 JS 侧声明的期望值）：

| 型号 | 连接 | PID | 十进制 | JS 侧 UsagePage |
|---|---|---|---|---|
| T4N2 / Nova 2 Lite | Wired | `0x100F` | 4111 | `65535` (0xFFFF = 不区分) |
| T4N2 / Nova 2 Lite | Wireless | `0x1098` | 4248 | `65535` |
| T3XS | Wired | `0x105A` | 4186 | `65535` |
| T3XS | Wireless | `0x10BE` | 4286 | `65535` |
| N2S | Wired | `0x1141` | 4417 | `65535` |
| N2S | Wireless | `0x10BD` | 4285 | `65535` |
| T3Pro | Wired | `0x1050` | 4176 | `65535` |
| T3Pro | Wireless | `0x103E` | 4158 | `65520` (0xFFF0) |
| T4NPro | Wired | `0x100E` | 4110 | `65535` |
| T4NPro | Wireless | `0x103E` | 4158 | `65520` |
| T3Lite | Wired | `0x1093` | 4243 | `65520` |
| T3CE | Wired | `0x103D` / `0x10FF` / `0x090D` | 4157 / 4351 / 2317 | `65520` |
| C2 | Wired | `0x101D` / `0x1053` | 4125 / 4179 | `65520` |
| C2 | Wireless | `0x102A` / `0x100B` | 4138 / 4107 | `65520` |
| G7ProCE | 多组 | `0x10B7`/`0x10C5`/… | 见 main.js | `65520` |
| G7ProS | 多组 | `0x0908`/`0x0921` | 2312 / 2337 | `65520` |
| K2_8K | Wired | `0x108E` / `0x0933` | 4238 / 2355 | `65520` |
| K2_8K | Wireless | `0x109F` / `0x0934` | 4255 / 2356 | `65520` |
| X7 | Wired | `0x10D5` | 4309 | `65520` |

`UsagePage` 的四种取值含义（对应 `isSupportedDevice` 的过滤逻辑）：

| 值 | 含义 |
|---|---|
| `65535` (0xFFFF) | **不区分**（`isSupportedDevice` 里直接跳过 usagePage 比较），只按 vid/pid 认 |
| `65520` (0xFFF0) | 老机型厂商页 |
| `65402` (0xFF7A) | 新机型厂商页（**C3 / N3S 用这个**） |
| `-1` | 该机型不暴露 gamepad 集合（`GamepadUsagePage: -1`） |

> ⚠️ 注意 T4N2 / T3XS / N2S 在 **JS 侧**声明 `65535`（不区分），
> 但 **DLL 侧** `C3_Execute` / `N2S_Execute` / `T3XS_Execute` 里明确 `push 0xFF7A` 过滤。
> 即：它们实际也用 `0xFF7A` 接口，只是 JS 那层不校验。见第 4 节。
>
> 但它们的**帧内容与本协议不同**（T4N2 的 `0x20` 载荷布局是旧版），
> 所以即使接口一样，也**不要拿本文档的偏移去解它们的 0x20 响应**。

## 4. 反汇编证据：DLL 里的 (pid, vid, usagePage) 三元组

在 `sapjoyuniapis_t4n2_x86_v2609081/sapjoyuniapis.dll` 里扫描
`push <imm32>; push <imm32>; push 0x3537` 模式，得到：

```
usagePage=0xFF7A pid=0x100F (4111)   ← T4N2 有线
usagePage=0xFF7A pid=0x1098 (4248)   ← T4N2 2.4G
usagePage=0xFF7A pid=0x10BD (4285)   ← N2S 2.4G
usagePage=0xFF7A pid=0x10E8 (4328)   ← N3S 有线
usagePage=0xFF7A pid=0x10E9 (4329)   ← N3S 2.4G
usagePage=0xFF7A pid=0x10ED (4333)   ← C3 有线
usagePage=0xFF7A pid=0x10EF (4335)   ← C3 2.4G
usagePage=0xFF7A pid=0x1141 (4417)   ← N2S 有线
```

`C3_Execute` 入口处的原文（r2 反汇编）：

```
0x100331f3   push 0x10ed          ; pid = 4333
0x100331f8   push 0x3537          ; vid = 13623
0x100331fd   call fcn.10061640    ; 按 vid/pid 找 HID 设备
...
0x1003320b   mov edx, 0xff7a      ; usagePage
0x10033210   cmp word [ecx + 0x18], dx   ; 比对 usagePage
```

即：**DLL 打开设备的三元组就是 `(0x3537, 0x10ED, 0xFF7A)`**，与 JS 侧完全一致。

---

## 5. 枚举时怎么筛（推荐做法）

### 5.1 官方做法（`isSupportedDevice`）

官方按 **(vid, pid, usagePage)** 三元组认设备：

```
vendorId  == ConfigModeVid
productId == ConfigModePid
UsagePage == 65535  ?  跳过 usagePage 校验  :  usagePage 必须相等
```

注意：官方**不校验** `usage`（子用途号），也**不校验** `interface`。

### 5.2 推荐做法（更稳）

```
主判据：usage_page == 0xFF7A
次判据：usage == 0x0001           （用来在同 usagePage 的多个集合里排序）
辅助：  vendor_id == 0x3537       （避免误碰别家设备）
参考：  product_id                （只用来标注机型/连接方式，不参与过滤）
```

**为什么不建议用 pid 硬过滤**：

- 同一机型不同批次/固件会换 pid（T3CE 就有 `0x103D` / `0x10FF` / `0x090D` 三组）；
- 有线 / 2.4G / 未来蓝牙可能共用或分列 pid；
- 用 pid 白名单会导致新版固件"找不到设备"。

**为什么不要用 interface 号**：

- `interface` 是操作系统枚举顺序的产物，Windows 上是 `mi_XX`，Linux/macOS 上根本不是这个概念；
- 官方 C3 侧只用过 usagePage；写死 `interface == 2` 的是 T4N2 的另一段代码。

### 5.3 平台差异

| 平台 | path 形态 | 备注 |
|---|---|---|
| Windows | `\\?\hid#vid_3537&pid_10ed&mi_02#...` | `mi_XX` 是接口号，**不要写死** |
| Linux | `/dev/hidrawN` | 需 `udev` 权限，通常 root 或加 `plugdev` 组 |
| macOS | IOHIDDevice 的 `Transport` 字段 | node-hid / hidapi 都用它 |

Windows 上的 `mi_XX` 只是一种**观察到的常见排布**（同一机型不同固件也可能不同）：

```
mi_00  → usagePage 0x0001 usage 0x0005  (gamepad)
mi_01  → usagePage 0x0001 usage 0x0006  (keyboard)
mi_02  → usagePage 0xFF7A usage 0x0001  (vendor config)  ★ 常见，但请以枚举结果为准
```

> 官方 C3 侧代码**没有**用 interface 号过滤，只用 usagePage；
> T4N2 的代码里才写了 `interface === 2`。所以**永远按 usagePage 筛**。

---

## 6. 一键枚举

```bash
cd python
python3 scripts/discover.py            # 人类可读
python3 scripts/discover.py --json     # 机器可读
```

输出示例（虚构）：

```
共 5 个 GameSir HID 接口：

★ C3 / Cyclone 3   link=2.4G 接收器 vid=0x3537 pid=0x10EF if=2 usagePage=0xFF7A usage=0x0001
      path=b'\\\\?\\hid#vid_3537&pid_10ef&mi_02#7&1a2b3c4d&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}'
  C3 / Cyclone 3   link=?      vid=0x3537 pid=0x10EF if=0 usagePage=0x0001 usage=0x0005
  ...
```

只看 ★ 那行即可。

---

## 7. 同一时刻只能一个进程打开

Windows 上 HID 接口默认**允许共享打开**，但读操作会互相抢包。
官方 Connect 运行时会持续读这个接口，导致你的脚本读不到自己的响应。

**做法**：跑脚本前退出 Connect（托盘也要退），或者接受偶尔超时重试。

Linux 上如果是独占打开（`hidraw` 默认允许多进程读），同样建议先停掉占用者：

```bash
sudo lsof /dev/hidraw* | grep -i gamesir
```

---

## 8. 蓝牙下的 pid

官方 1.17.5 **没有**为 C3/N3S 定义蓝牙 pid —— 设备表里这两个机型只有 `Wired` / `Wireless` 两种 mode。
因此蓝牙模式下：

- 枚举到的可能仍是 `0x10ED`/`0x10EF`（如果系统把 BLE HID 也映射成同样 pid），
  也可能是 Windows 生成的别的 pid；
- **判断依据仍然是 usagePage** —— 只要出现 `0xFF7A` 就能用本协议；
- 若完全不出现 `0xFF7A`，走 BLE GATT `0x180F/0x2A19`，见 `03_connection_modes.md`。

脚本已按此设计（`find_c3_paths(vendor_id=None)` 可全系统扫）。
