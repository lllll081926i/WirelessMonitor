# 02 · 电量读取（核心）

> 来源：`evidence/02_c3_codec.js` 的 `decodeBaseInfo`、`evidence/03_c3_protocol_class.js` 的 `getBaseInfo`、
> `evidence/09_c3_proxy_battery_poll.js` 的 `pollBattery`。全部是官方实现原文。

---

## 1. 一句话结论

```
发（65 字节）：00 20 00 04 24 00 00 ... 00
收（≥35 字节）：20 00 23 <31 字节载荷> <校验>
电量 = 载荷[18]        （0..100，单位 %）
充电/USB 在位 = 载荷[19]（1 = USB 供电或底座在位，0 = 电池供电）
```

就这两行。下面全是细节。

---

## 2. 官方是怎么读的

### 2.1 协议层（`C3Protocol.getBaseInfo`，evidence/03 第 26449 行）

```js
async getBaseInfo() {
  const e = await this.request(i.C3_COMMAND.BaseInfo, i.C3_ACTION.Query,
                               o.default.encodeBaseInfoRequest());
  return o.default.decodeBaseInfo(e.data);
}
```

- `C3_COMMAND.BaseInfo = 32 (0x20)`
- `C3_ACTION.Query = 0`
- `encodeBaseInfoRequest()` → `Buffer.alloc(0)`，**空载荷**

### 2.2 载荷解析（`decodeBaseInfo`，evidence/02 第 16775 行）

```js
function I(e) {                    // decodeBaseInfo(data)
  const t = Buffer.from(e);
  return {
    mac:                Array.from(t.slice(0, 6)),
    hardwareVersion:    l(t, 6),    // u16LE
    bluetoothVersion:   l(t, 8),    // u16LE
    firmwareVersion:    l(t, 10),   // u16LE
    dateYear:           l(t, 12),   // u16LE
    dateMonth:          u(t, 14),   // u8
    dateDay:            u(t, 15),   // u8
    protocolVersion:    l(t, 16),   // u16LE
    battery:            u(t, 18),   // ★ 电量
    usbConnected:       u(t, 19),   // ★ 1=USB/充电在位
    deviceId:           u(t, 20),
    jointlyFlag:        u(t, 21),
    systemLayout:       u(t, 22),
    uuid:               Array.from(t.slice(23, 31))
  };
}
```

**载荷是 31 字节**，所以整帧的 `length = 31 + 4 = 35 = 0x23`。
（实测若固件回更多字节，`data` 会更长，但前 31 字节布局不变。）

### 2.3 上层怎么用（evidence/09，`pollBattery`）

```js
const t = await e.getBaseInfo();
const r = { batteryLevel: t.battery, chargeState: t.usbConnected ? 1 : 0 };
c.default.dispatch("updateDeviceProperties", { deviceId: this.path, state: r });
```

```js
startBatteryPolling() {
  this.stopBatteryPolling();
  this.batteryPollTimer = setInterval(() => this.pollBattery(), 6e4);   // 60 秒
}
```

**官方就是每 60 秒发一次 `0x20` 查询。** 没有推送、没有订阅、没有 BLE 通知。

---

## 3. 完整报文示例

### 请求（写入 HID，65 字节）

```
00 20 00 04 24 00 00 00 00 00 ... 00
│  │  │  │  └─ checksum = 0x20+0x00+0x04 = 0x24
│  │  │  └──── length   = 4（空载荷 + 4）
│  │  └─────── action   = 0（Query）
│  └────────── command  = 0x20（BaseInfo）
└───────────── report id = 0x00
```

### 响应（设备回，此处为一台虚构示例设备的实际结构）

```
20 00 23 11 22 33 44 55 66 00 01 05 00 10 01 ea 07 0a 0e 02 00 57 01 01 00 00 ...
│  │  │  └─────────────────────────────────────────────────────────┘
│  │  └──── length = 0x23 = 35（31 字节载荷 + 4）
│  └─────── action = 0
└────────── command = 0x20

载荷分解：
  [0..5]   11 22 33 44 55 66   MAC
  [6..7]   00 01                硬件版本 0x0100
  [8..9]   05 00                蓝牙版本 0x0005
  [10..11] 10 01                固件版本 0x0110（BCD → "1.10"）
  [12..13] ea 07                年 2026
  [14]     0a                   月 10
  [15]     0e                   日 14
  [16..17] 02 00                协议版本 2
  [18]     57                   ★ 电量 = 0x57 = 87 (%)
  [19]     01                   ★ USB/充电在位 = 1
  [20]     01                   设备 ID
  [21]     00                   联名标志
  [22]     00                   系统布局
  [23..30] 00 00 00 00 00 00 00 00   UUID
  末尾 1 字节 checksum
```

对应字节流（可直接对照 `evidence/10_reference_frames.txt`）：

```
200023112233445566000105001001ea070a0e02005701010000000000000000000023
```

（这条就是 `evidence/10_reference_frames.txt` 里的 `BaseInfo response raw`，可逐字节对照。）

---

## 4. 电量字段语义（务必注意）

### 4.1 单位与范围

- 原始值 `battery` 就是 **百分比整数 0..100**，不需要再换算。
- 官方 `pollBattery` **不做 clamp**，直接透传 `t.battery`。
- 某些老机型（DLL 路线）会做 `Math.round(100 < battery ? 100 : battery)`，
  C3 这条纯 HID 路线没有这一步 —— 说明固件本身就保证 ≤100。
- **防御性写法**：拿到后仍建议 `min(100, max(0, v))`，并在 `0` 时提示"可能未校准/待机"。

### 4.2 充电状态

`usbConnected` 字段：

| 值 | 含义 |
|---|---|
| 1 | USB 线在位 / 充电底座在位（可能正在充电，也可能已充满） |
| 0 | 纯电池供电（2.4G 或蓝牙） |

官方把它映射成界面 `chargeState`（`usbConnected ? 1 : 0`）。

**注意**：这是"**是否接 USB**"，不是"是否正在充电"。要判断"充满"，
需结合 `battery == 100 && usbConnected == 1`。
某些机型还会用 `battery` 的 bit7 表示充电中（DLL 路线的 `supportRichCharginInfo`），
**C3 的纯 HID 路线没有这个位**，`0x20` 的 `battery` 是纯数值。

### 4.3 2.4G 与有线读到的电量是同一个

2.4G 接收器（`0x10EF`）会把 `0x20` 请求**透传给手柄**，再由接收器把应答回给主机。
所以：
- 有线时 `0x20` 回的是手柄自身电量；
- 2.4G 时 `0x20` 回的**依然是手柄自身电量**（不是接收器电量）；
- 若接收器不在位 / 手柄已关机 → 请求**超时**（1800 ms 内无应答）。
  这就是官方 `pollBattery` 里的 `catch` 分支。

---

## 5. 官方源码里的关键细节（容易踩坑的地方）

### 5.1 读取前不需要先 selectProfile

`getBaseInfo()` 是**全局指令**，不依赖 `selectProfileDataAccess()`。
只有读 `KeyProfiles / Sticks / Trigger / Light` 这些**配置项**才需要先选槽位。
→ 只读电量时，**不要**多发 `0x32`，多发反而可能打断固件状态机。

### 5.2 不需要开 RawReport

`setRawReport(1)` 是为了拿 `0xF4` 实时按键流。读电量用不上。
→ 只读电量时**不要**发 `0x23`。

### 5.3 心跳可以省，但长跑要开

一次性读电量：`open → 0x20 → close` 即可。
常驻电量显示：建议 1 s 心跳 + 60 s 轮询（和官方一致）。轮询可以自己调快，
实测（社区反馈）10–30 s 也稳；但官方保守用 60 s，说明**没必要更密**。

### 5.4 读电量的最小实现（伪代码，任何语言通用）

```
open HID device (vid=0x3537, usagePage=0xFF7A, usage=0x0001)
write  [0x00, 0x20, 0x00, 0x04, 0x24]  + 60 个 0x00
loop read up to 1800 ms:
    buf = read(64)
    if buf[0] == 0x00: buf = buf[1:]        # 剥 report id
    if buf[0] != 0x20: continue              # 不是 BaseInfo 响应
    len = buf[2]
    if sum(buf[0:len-1]) & 0xFF != buf[len-1]: continue   # 校验失败
    battery = buf[3 + 18]                    # = buf[21]
    charging = buf[3 + 19]                   # = buf[22]
    return battery, charging
```

**注意下标换算**：`data` 是 `frame[3 : length-1]`，所以
`battery = frame[3 + 18] = frame[21]`，`charging = frame[22]`。

---

## 6. Python 用法（三种粒度）

### 6.1 命令行（最省事）

```bash
cd python
pip install hid

python3 scripts/read_battery.py
# Cyclone 3 [2.4G 接收器] /dev/hidraw3
#   电量     : 87%  (电池)
#   MAC      : 11:22:33:44:55:66
#   固件     : 1.10  (raw 0x0110)
#   接收器   : 0x0A0B
#   出厂/构建: 2026-10-14
#   协议版本 : 2

python3 scripts/read_battery.py --field battery        # 只输出 87
python3 scripts/read_battery.py --json                 # 完整 JSON
python3 scripts/read_battery.py --watch 10             # 每 10 s 刷新
python3 scripts/read_battery.py --all                  # 多设备
```

### 6.2 库调用

```python
import sys; sys.path.insert(0, "python")
from gamesir import c3_hid

path = c3_hid.find_c3_paths()[0]
with c3_hid.C3Channel(path) as ch:
    info = ch.get_base_info()
    print(info.battery, info.charging, info.mac_str, info.firmware_str)
    print(ch.get_dongle_version())     # 仅 2.4G 有意义
```

### 6.3 只要报文（连 hid 库都不想引）

```python
from gamesir import c3_protocol as p
p.build_baseinfo_query()[:5].hex()     # '0020000424'
p.decode_baseinfo(resp_data).battery
```

`c3_protocol.py` **零依赖**，可直接抄进任何工程（也可以整段翻成 C#/C/Go）。

---

## 7. 给第三方软件接入

### 7.1 通用步骤

1. **枚举** HID 接口，筛选条件（按优先级）：
   - `usagePage == 0xFF7A (65402)` 且 `usage == 0x0001`  ← **主判据**
   - 辅助：`vendorId == 0x3537`，`productId ∈ {0x10ED, 0x10EF}`
   - **不要**依赖 `productId` 唯一值，固件升级可能改 pid；也不要依赖 `interface == 2`
     （那是 Windows 枚举顺序的巧合，Linux/macOS 上不成立）
2. 打开该 path（读写方式，非独占独占均需注意：Windows 上必须允许共享读写）。
3. 写 65 字节（`00` + 64 帧）。
4. 读循环，剥 report id，校验累加和，取 `frame[21]`。
5. 60 s 轮询一次（或按你需要）。

### 7.2 C#（HidSharp / HidLibrary）

```csharp
// 使用 HidSharp
var dev = DeviceList.Local.GetHidDevices(0x3537)
    .First(d => d.MaxInputReportLength >= 64
             && d.GetReportDescriptor().DeviceItems.Any(i =>
                    i.Usage.Page == 0xFF7A));   // 关键判据
using var stream = dev.Open();
byte[] frame = new byte[65];
frame[0] = 0x00; frame[1] = 0x20; frame[2] = 0x00; frame[3] = 0x04; frame[4] = 0x24;
stream.Write(frame, 0, frame.Length);          // hidapi/HidSharp 会自动补 report id 时改用 64
byte[] buf = new byte[dev.MaxInputReportLength];
int n = stream.Read(buf, 0, buf.Length);
int off = (buf[0] == 0x00) ? 1 : 0;
int len = buf[off + 2];
int battery = buf[off + 3 + 18];               // ★
bool charging = buf[off + 3 + 19] != 0;
```

> HidSharp 的 `Open()` 写入时若设备声明 report id 为 0，`frame[0]` 就应当填 `0x00`
> （即上例的 65 字节）。HidLibrary 的 `WriteReport` 行为类似。若发现设备无响应，
> 先试 65 字节版本，再试 `frame[0]=0x20` 的 64 字节版本（把 report id 吞掉）。

### 7.3 Node.js（node-hid，和官方同栈）

```js
const HID = require('node-hid');
const devs = HID.devices().filter(d => d.usagePage === 0xFF7A && d.usage === 0x0001);
const dev = new HID.HID(devs[0].path);
const frame = Buffer.alloc(65);
frame[0] = 0x00; frame[1] = 0x20; frame[2] = 0x00; frame[3] = 0x04; frame[4] = 0x24;
dev.write([...frame]);
dev.on('data', buf => {
  if (buf[0] === 0x00) buf = buf.subarray(1);
  if (buf[0] !== 0x20) return;
  const len = buf[2];
  let sum = 0; for (let i = 0; i < len - 1; i++) sum = (sum + buf[i]) & 0xFF;
  if (sum !== buf[len - 1]) return;
  console.log('battery', buf[3 + 18], 'usb', buf[3 + 19]);
  dev.close();
});
```

### 7.4 C / C++（hidapi）

```c
hid_device *h = hid_open_path(path);          // path 从 hid_enumerate 拿
unsigned char out[65] = {0};
out[0] = 0x00; out[1] = 0x20; out[2] = 0x00; out[3] = 0x04; out[4] = 0x24;
hid_write(h, out, 65);
unsigned char in[64];
while (hid_read_timeout(h, in, sizeof in, 1800) > 0) {
    int off = (in[0] == 0x00) ? 1 : 0;
    if (in[off] != 0x20) continue;
    int len = in[off + 2];
    unsigned sum = 0; for (int i = 0; i < len - 1; i++) sum += in[off + i];
    if ((sum & 0xFF) != in[off + len - 1]) continue;
    printf("battery=%d usb=%d\n", in[off + 3 + 18], in[off + 3 + 19]);
    break;
}
```

### 7.5 不要做的事

- ❌ 不要想当然用 `hid_read` 拿到 65 字节后再按 65 去算偏移 —— 剥 id 后再按 64 帧算。
- ❌ 不要并发发多个请求（官方是串行队列，并发会让响应错配）。
- ❌ 不要用 `0x00` 之外的值当 report id。
- ❌ 不要把 `battery` 当 0..255 处理 —— 它是百分比。
- ❌ 不要在未退出 GameSir Connect 时打开设备（会 `hid_open` 失败或读到空）。

---

## 8. 排错对照表

| 现象 | 原因 | 处理 |
|---|---|---|
| `hid_open` 失败 / 打开空 | GameSir Connect 独占 | 退出官方程序，或杀掉后台进程 |
| 写入成功但一直超时 | 少了 report id `0x00` / 只写了 5 字节 | 写满 65 字节 |
| 超时但设备在线 | 选错接口（拿到 gamepad 集合而非 `0xFF7A`） | 按 usagePage 重新筛 |
| 收到 64 字节但 `frame[0] != 0x20` | 是 `0xF4` 实时上报混进来 | 跳过非 `0x20` 帧继续读 |
| 校验一直是 false | 读到了别的接口的数据 / 长度字段错位 | 打印完整 hex 对照本文示例 |
| 电量一直是 0 | 手柄电池耗尽 / 刚插上未初始化 | 等 3–5 s 再读一次 |
| 2.4G 超时 | 接收器在手但手柄关机 | 打开手柄 |
| 蓝牙下完全找不到 `0xFF7A` | 蓝牙通道不暴露该接口 | 走 `bt_gatt_battery.py`（BLE GATT） |

---

## 9. 验证清单

- [ ] `python3 tests/test_protocol.py` 全绿（25 项）
- [ ] `python3 scripts/hidmon.py --dry-run` 的报文前缀与 `evidence/10_reference_frames.txt` 逐字节一致
- [ ] 真机读到的电量 == GameSir Connect 界面显示的电量（±0）
- [ ] 拔掉 USB 线后 `charging` 从 1 变 0，电量数值不变
- [ ] 2.4G 接收器下读到的是手柄电量（对比有线读数应基本一致）
