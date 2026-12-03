# 03 · 三种连接方式：USB 有线 / 2.4G / 蓝牙

> 这一篇讲清楚：**每种连接下，PC 端到底能不能读到电量、走哪条路、报文一样不一样。**

---

## 0. 先说结论

| 连接 | 官方 PC 端支持 | 电量怎么读 | 报文是否相同 |
|---|---|---|---|
| **USB 有线** `pid 0x10ED` | ✅ 完整支持 | HID 私有帧 `0x20` | 基准 |
| **2.4G 接收器** `pid 0x10EF` | ✅ 完整支持 | HID 私有帧 `0x20`（接收器透传） | **与有线完全相同** |
| **蓝牙 (HOGP / BLE)** | ❌ 官方 1.17.5 没有蓝牙配置通道 | ① 探测是否有 `0xFF7A` 接口，有则同报文<br>② 否则读标准 BLE 电量服务 `0x180F / 0x2A19` | ① 相同；② 完全不同 |

---

## 1. USB 有线（`pid = 0x10ED`）

### 1.1 设备描述（main.js 设备表原文）

```js
{
  Model: "C3",
  ProductName: "CYCLONE 3",
  ProductType: "C3",
  Modes: [{
    Mode: "Wired",
    ConfigModeVid: 13623,      // 0x3537
    ConfigModePid: 4333,       // 0x10ED
    UsagePage: 65402,          // 0xFF7A  ← 配置/控制接口
    GamepadUsagePage: -1,
    HandleByDll: false         // ← 纯 HID，不走 DLL
  }]
}
```

### 1.2 HID 接口构成

C3 是**复合 HID 设备**，会枚举出多个接口。你需要的是 **`usagePage = 0xFF7A` + `usage = 0x0001`** 那个（厂商自定义集合）。

枚举后大致会看到这些子集合（顺序/接口号随平台与固件变化，**不要写死**）：

| usagePage | usage | 用途 |
|---|---|---|
| 0x0001 | 0x0005 | 标准游戏手柄（Windows 走 XInput / 标准 HID 游戏控制器） |
| 0x0001 | 0x0006 | 键盘（映射功能用） |
| **0xFF7A** | **0x0001** | **厂商配置/控制接口 ← 本协议用这个** |
| 其它 | — | 媒体键、鼠标等子集合 |

官方的匹配条件（`isSupportedDevice`，原文）：

```js
isSupportedDevice: ({vendorId: e, productId: t, usagePage: r}) =>
  N.some(a => !(
       !0 === a.Unsupported
    || a.ConfigModeVid != e            // vid 必须对上
    || a.ConfigModePid != t            // pid 必须对上
    || 65535 == a.UsagePage            // 声明 0xFFFF 的机型不校验 usagePage
    || a.UsagePage && r && a.UsagePage != r   // 否则 usagePage 必须对上
    || !0 === a.HandleByDll
  ))
```

即官方按 **(vid, pid, usagePage) 三元组**认设备；`usage`（子用途号）它并不校验。

> ⚠️ 官方 C3 侧代码**没有**用 `interface` 号选接口。
> 唯一写死 `interface === 2` 的是 **T4N2** 的监听/升级代码（`main.js:24431/24633`），
> 那是另一套机型，不能套到 C3 上。
>
> **实践建议**：以 `usagePage == 0xFF7A` 为主判据，`usage == 0x0001` 做二次确认，
> vid 做辅助；**不要**依赖 pid（固件升级可能改 pid，见 `05_device_table.md` 第 3 节 T3CE 就有 3 组），
> 更不要依赖 `interface` 号。Linux 上对应 `/dev/hidrawN`，macOS 上对应 `IOHIDDevice`。
>
> `scripts/` 里的实现正是按这个思路写的：`enumerate_devices()` 先按 usagePage 命中，
> 再按 `usage == 1` 排序，最后用 pid 只做"机型/连接方式"标注。

### 1.3 读写流程

```
open(usagePage=0xFF7A, usage=0x0001)
write([0x00] + encode_frame(0x20, 0x00, []))     # 65 字节
read()  →  0x20 响应  →  battery = payload[18]
```

无需握手、无需认证、无需先选配置槽。

### 1.4 已确认能力（C3 有线）

| 功能 | 指令 | 状态 |
|---|---|---|
| 电量 / MAC / 固件 / 日期 | `0x20` | ✅ |
| 灯光读 / 写 / 复位 | `0x27` | ✅ |
| 实时按键 / 摇杆 | `0xF4`（需先 `0x23` 开） | ✅ |
| 灯珠实际颜色 | `0xF6`（自动上报） | ✅ |
| 配置槽切换 / 名称 / 映射 / 摇杆曲线 / 扳机 / 宏 / 校准 / 回报率 / 震动 | 见 `06_command_reference.md` | ✅ |

---

## 2. 2.4G 接收器（`pid = 0x10EF`）

### 2.1 设备描述

```js
t.dongleConfig = (0, n.createC3DeviceConfig)({
  model: "C3_Dongle",
  productName: "C3 Dongle",
  productType: "C3",
  pid: 4335,            // 0x10EF
  mode: "Wireless",
  ...
})
```

### 2.2 关键点：**协议完全一样**

接收器在 USB 侧伪装成和手柄一模一样的一台设备（同样的 VID、同样的 `usagePage=0xFF7A`、
同样的 report 长度），把所有 `0x20~0x36` 帧**透传**给空中的手柄，再把应答回给主机。

因此：

- 报文格式：**完全相同**
- 电量偏移：**完全相同**（`payload[18]`）
- 唯一的区别：`0x36 DongleVersion` 指令现在有意义了（返回接收器固件版本，u16LE）

```js
// 只有 pid === 4329/4335 这类 dongle 才去读接收器版本
getDongleVersion: async (e, t) => {
  if (4329 !== t.productId) return "";    // N3S 的例子，C3 同理只对 4335 生效
  try { return formatFirmwareVersion(await e.getDongleVersion()); }
  catch { return ""; }
}
```

### 2.3 用 Python 判断当前是不是 2.4G

```python
from gamesir import c3_hid
devs = c3_hid.enumerate_devices()
for d in devs:
    if d["is_c3_config_interface"]:
        print(d["product_id"], d["link"])
        # 0x10ED → "USB 有线"
        # 0x10EF → "2.4G 接收器"
```

### 2.4 2.4G 的特有坑

| 现象 | 原因 | 处理 |
|---|---|---|
| 刚插接收器就超时 | 接收器已枚举，但手柄还没和它配对/开机 | 打开手柄，等手柄灯常亮后重试 |
| 偶尔超时 | 2.4G 空口丢包 | 重试 3 次；官方 `pollBattery` 也是靠下一轮 60 s 轮询兜底 |
| 读到的 MAC 是手柄的 | 正常 —— 接收器透传手柄的 BaseInfo | 无需处理 |
| `usbConnected` 一直 = 0 | 手柄在电池供电（没插线） | 正常，说明电量来自电池 |
| `usbConnected` = 1 | 你同时插了 USB 线（边充边用） | 正常 |

### 2.5 一个容易误解的点

**接收器本身没有电池。** `0x20` 返回的 `battery` 永远是**手柄**的电量。
官方代码里没有任何"读接收器电量"的指令 —— 因为不存在。

---

## 3. 蓝牙

### 3.1 官方 1.17.5 的立场：**不支持蓝牙配置通道**

这是从代码里查出来的硬事实，不是猜测：

```bash
# 在 dist/electron/main.js（1.2 MB，全部主进程逻辑）里搜索：
grep -c "noble"          → 0
grep -c "0x180F"         → 0
grep -c "0x2A19"         → 0
grep -c "batteryService" → 0
grep -c "bluetoothctl"   → 0
```

- 依赖清单 `package.json` 里**没有任何 BLE 库**（没有 `noble`、`@abandonware/noble`、`node-ble`）。
- 设备表里所有 mode 只有 `"Wired"` / `"Wireless"` / `"Unsupported"` 三种，
  **没有 `"Bluetooth"`**。
- 唯一出现"蓝牙"字样的地方是更新日志文案（"修复部分手机在安卓模式下蓝牙连接异常的问题"），
  和一段 `bluetoothVersion` 字段名（`0x20` 载荷 offset 8，是**手柄固件里编译的蓝牙协议栈版本**，不是连接状态）。

**结论**：官方 PC 端只认 USB 与 2.4G。蓝牙模式是给手机用的（GameSir 手机 App 走 BLE）。

### 3.2 那么 PC 上怎么在蓝牙下读电量？两条路

#### 路线 A：手柄在蓝牙下仍暴露 `0xFF7A` → 直接用同一套报文

部分 GameSir 手柄（尤其支持"蓝牙 HID + 厂商通道"的型号）在 BLE HID 里会带一个
vendor-defined report。这种情况下 Windows 会枚举出一个 `usagePage=0xFF7A` 的 HID 集合，
**报文与有线/2.4G 完全一致**，`read_battery.py` 直接能读到。

脚本已经按这个设计：`find_c3_paths()` 只看 `usagePage/usage`，不看 pid，
所以蓝牙下只要暴露了该集合就会被自动发现。

```bash
python3 scripts/discover.py           # 看有没有 ★ 行（不管 pid 是多少）
python3 scripts/read_battery.py       # 有就直接读
```

#### 路线 B：没有 `0xFF7A` → 读标准 BLE 电量服务

几乎所有蓝牙手柄都会实现 GATT 的 **Battery Service**：

| 项 | 值 |
|---|---|
| Service UUID | `0000180F-0000-1000-8000-00805F9B34FB` |
| Characteristic | `00002A19-0000-1000-8000-00805F9B34FB` (Battery Level) |
| 属性 | Read + Notify |
| 值 | **1 字节 uint8，0..100，单位 %** |

用 `bleak`（跨平台，Windows/macOS/Linux 都行）：

```bash
pip install bleak
python3 scripts/bt_gatt_battery.py --scan           # 先扫，找到手柄的地址
python3 scripts/bt_gatt_battery.py --address AA:BB:CC:DD:EE:FF
python3 scripts/bt_gatt_battery.py --name GameSir --notify 30   # 订阅通知 30 秒
```

脚本行为：
1. 扫 BLE 设备，列出名字里含 `GameSir` / `Cyclone` / `C3` 的，以及所有暴露 `0x180F` 的；
2. 连上后先 `read` 一次 `0x2A19`；
3. 再 `start_notify`，把推送的电量打印出来；
4. 退出时 `stop_notify` + `disconnect`。

### 3.3 蓝牙模式的常见坑

| 现象 | 原因 | 处理 |
|---|---|---|
| BLE 扫不到设备 | 手柄没进配对模式 | 按住手柄配对键（通常是 Home + X 或专用键）直到灯快闪 |
| 扫到但连不上 | 已被 Windows 配对并占用 HID 栈 | 系统设置里"删除设备"，再用脚本连；或反之（系统连着，脚本只读系统 API） |
| 连上但找不到 `0x2A19` | 该固件没实现标准电量服务 | 只能回落路线 A；两条都不行则蓝牙下拿不到电量 |
| 读到的电量与手柄灯不一致 | 部分固件按 10% 档位上报 | 属固件行为，无法从协议侧修正 |
| Windows 上 `BleakClient` 报 `EOF` | 蓝牙适配器驱动问题 | 换 USB 蓝牙 dongle，或先用 `--scan` 确认能稳定扫到 |

### 3.4 蓝牙 vs 2.4G 的取舍（如果只是想读电量）

- **2.4G 更好**：报文和有线一模一样，延迟低，不需要配对流程，脚本直接跑。
- 蓝牙只在"没有接收器 / 接收器被别人占用 / 必须无线且不想插 dongle"时才考虑。
- 蓝牙下若路线 A 成立（有 `0xFF7A`），那它和 2.4G 一样好用，还省一个 USB 口。

### 3.5 想自己验证蓝牙下到底有没有厂商通道

```python
# 用 bleak 把设备的所有 service / characteristic 打出来
import asyncio
from bleak import BleakClient

async def dump(addr):
    async with BleakClient(addr) as c:
        for s in c.services:
            print("SERVICE", s.uuid, s.description)
            for ch in s.characteristics:
                print("   CHAR", ch.uuid, ch.properties)

asyncio.run(dump("AA:BB:CC:DD:EE:FF"))
```

- 如果出现 `0000FF7A-...` 之类的自定义 service，说明厂商通道在 BLE 上换了 UUID
  （HID 的 usagePage 概念在 GATT 里不存在，会变成一个 vendor service）。
  这种情况报文字节大概率仍是那套 64 字节帧，但**需要通过 GATT write/notify 而不是 HID 接口**，
  需要实测确认（本环境无设备，未能验证）。
- 如果只有 `0x180F`，就走路线 B。

---

## 4. 三种连接的能力对照总表

| 能力 | USB 有线 | 2.4G | 蓝牙(路线A) | 蓝牙(路线B) |
|---|---|---|---|---|
| 电量 | ✅ `0x20[18]` | ✅ `0x20[18]` | ✅ `0x20[18]` | ✅ GATT `0x2A19` |
| 充电/USB 在位 | ✅ `0x20[19]` | ✅ `0x20[19]` | ✅ | ❌（GATT 无此信息） |
| MAC / 固件版本 | ✅ | ✅ | ✅ | ❌ |
| 接收器版本 | —（无接收器） | ✅ `0x36` | — | — |
| 灯光读写 | ✅ | ✅ | ✅ | ❌ |
| 实时按键 `0xF4` | ✅ | ✅ | ✅ | ❌ |
| 灯珠回读 `0xF6` | ✅ | ✅ | ✅ | ❌ |
| 需要配对流程 | ❌ | 手柄与接收器出厂已配对 | ✅ | ✅ |
| 官方 Connect 支持 | ✅ | ✅ | ❌ | ❌ |

---

## 5. 脚本层面的自动适配

`c3_hid.py` 已做成**与连接方式无关**：

```python
def find_c3_paths(vendor_id=VID_GAMESIR):
    # 只看 usagePage==0xFF7A 且 usage==0x0001，不看 pid
```

因此：

```bash
# 三种连接通用
python3 scripts/read_battery.py

# 如果蓝牙换了 VID（少见），扫全系统
python3 -c "import sys;sys.path.insert(0,'python');from gamesir import c3_hid;print(c3_hid.find_c3_paths(vendor_id=None))"

# 蓝牙走 GATT
python3 scripts/bt_gatt_battery.py --scan
```

---

## 6. 待实测项（诚实标注）

以下内容**在本次逆向中无法在真机确认**（环境无手柄），文档已给出可执行的验证方法：

1. 蓝牙模式下 C3/N3S 是否在 HID 里暴露 `0xFF7A` 集合 —— 用 `scripts/discover.py` 一看便知。
2. 若暴露，64 字节帧是否与有线完全一致 —— 用 `scripts/hidmon.py --send "20000424"` 试。
3. 若走 GATT，`0x2A19` 是否存在 —— 用 `scripts/bt_gatt_battery.py --scan`。
4. 蓝牙下的厂商自定义 service UUID（若有）—— 用 3.5 节的 dump 脚本。

有设备后按上述顺序验证，任一条通过即可确定该机型蓝牙下的电量读取路径。
