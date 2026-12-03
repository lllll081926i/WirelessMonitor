# 01 · 协议总览：帧格式、校验、传输层

> 来源：`evidence/02_c3_codec.js`（`encodeFrame`/`decodeFrame`）、`evidence/04_hid_channel.js`（`HidRequestChannel`）。
> 这两个函数是官方原始代码，不是推测。

---

## 1. 帧结构（64 字节定长）

```
偏移   长度   字段        说明
─────────────────────────────────────────────────────────────
 0      1    command     指令号（0x20..0x36 为请求，0xF4..0xF6 为上报）
 1      1    action      动作号：0 读 / 1 写 / 2 复位 / 3 测试 / 4 停止 / 5 完成
 2      1    length      = 载荷长度 + 4（包含 cmd、action、length、checksum 四个字节）
 3      N    data        载荷，长度 = length - 4
 length-1 1  checksum    = (sum(frame[0 : length-1]) & 0xFF)
 其余        —           补 0x00，整帧固定 64 字节
```

官方实现（`evidence/02_c3_codec.js` 第 16711 行起）：

```js
function m(e, t, r = []) {          // encodeFrame(cmd, action, data)
  const a = Buffer.from(r);
  const n = a.length + 4;                      // length 字段
  if (n > Se.C3_FRAME_LENGTH) throw new RangeError(...);   // 64
  const i = Buffer.alloc(Se.C3_FRAME_LENGTH);  // 64 字节，其余为 0
  i[0] = 255 & e;                              // command
  i[1] = 255 & t;                              // action
  i[2] = 255 & n;                              // length
  a.copy(i, 3);                                // data
  let o = 0;
  for (let e = 0; e < n - 1; e++) o = 255 & o + i[e];   // 累加和
  return i[n - 1] = o;                         // checksum
}
```

**要点**

- 载荷最大 `64 - 4 = 60` 字节。
- `checksum` 是**简单字节累加和**（不是 CRC），取低 8 位。
- 校验范围是 `[0, length-1)`，**不含**校验位本身，也**不含** `length` 之后的填充 0。

---

## 2. 写给 HID 设备：前面要加 1 字节 report id

```js
writeFrame(e, t, r = []) {
  const a = this.options.encodeFrame(e, t, r);
  this.hid.write([0, ...Array.from(a)]);      // ← 关键：前置 0x00
}
```

所以实际写入 HID 的字节流是 **65 字节**：`0x00 || <64 字节帧>`。

`0x00` 是 HID **report id**。该接口的 Output Report 声明了 report id 0，因此必须占一字节。

> Windows（hidapi / WriteFile）会严格按 report id 分派；如果少了这个 0x00，或者只写 5 字节短包，
> 设备收不到 —— 这是最常见的"发了没反应"原因。

---

## 3. 读设备上报：可能要剥掉 report id

```js
function y(e) {                     // stripReportId
  const t = Buffer.from(e);
  const r = 1 < t.length && (t[1] === 0x20 || t[1] === 0x21 || ... );
  return 0 === t[0] && r ? t.slice(1) : t;
}
```

官方用「**第一个字节是 0，第二个字节是已知指令号**」来判断是否带 report id，命中就切掉。

Python 侧与此等价（`c3_protocol._strip_report_id`），所以 `decode_frame()` 对
`b"\x00" + frame` 和 `frame` 两种输入都能吃。

---

## 4. 请求 / 响应匹配

官方 `HidRequestChannel`（`evidence/04_hid_channel.js`）：

- 所有请求进入一条 **串行队列**（`this.queue = this.queue.then(...)`），同一时刻只有一个在飞。
- 每次请求注册 `{command, action, resolve, reject, timer}`。
- 收到帧后按 **command + action 双匹配**找回对应 promise；匹配上就清定时器、resolve。
- 超时 `REQUEST_TIMEOUT = 1800` ms，超时抛 `C3 command 0x.. timeout`。
- 校验失败的响应**直接丢弃**并打 warning，不会 resolve。

```js
request(e, r = 0, n = [], i = t.REQUEST_TIMEOUT) {
  return this.enqueue(() => new Promise((t, o) => {
    const s = { command: e, action: r, resolve: t, reject: o,
                timer: setTimeout(..., i) };
    this.pending.push(s);
    this.writeFrame(e, r, n);
  }));
}
handleData(e) {
  const t = this.options.decodeFrame(e);
  if (!t) return;
  if ("response" !== t.kind) return;               // 上报帧不参与匹配
  if (!t.checksumValid) return void warn(...);     // 校验失败丢弃
  const r = this.pending.find(e => e.command === t.command && e.action === t.action);
  r && (this.pending = ..., clearTimeout(r.timer), r.resolve(t));
}
```

**实践建议**：自己写第三方软件时也照这个做 ——
1. 串行化，别并发发请求；
2. 按 `cmd+action` 匹配；
3. 校验失败要丢；
4. 超时给 1500–2000 ms。

---

## 5. 心跳

```js
async sendHeartbeat() {
  await this.channel.writeFrame(C3_COMMAND.Heartbeat, C3_ACTION.Notify, []);
}
// HeartbeatScheduler：setInterval(..., options.intervalMs || 1000)
```

- 报文：`21 00 04 25`（写设备时前缀 `00`）。
- 周期：**1000 ms**。
- 心跳是**只发不等**（`writeFrame` 不经队列、不注册 pending）。
- 官方**连接时立即 `open()` 就启动心跳**，设备断开后心跳抛错才停。

**是否必须发心跳？**
读电量的一次性场景不必发；但如果你要长时间挂着（比如做托盘常驻电量显示），
建议照官方每 1 s 发一次，否则某些固件会在十几秒后把链路判为空闲。
`c3_hid.C3Channel.start_heartbeat()` 已实现。

---

## 6. 时序：官方连上设备后干了什么

以 C3 为例（`evidence/09_c3_proxy_battery_poll.js`，`loadProfile()`）：

```
1. createProtocol(...) → protocol.open()       // 开 HID + 启动心跳
2. profileService.readAll():
     a. getBaseInfo()                          // ← 电量在这里（0x20）
     b. getProfileIndex()                      // 0x32 读当前配置槽
     c. 对 Profile1..4 + Shift 逐个 readProfileInternal()
          - selectProfileDataAccess(idx)       // 0x32 action=2
          - 依次读 KeyProfiles/Sticks/Motion/Triggers/Light/BasicInfo/...
3. getDongleVersion()                          // 0x36（仅 2.4G 接收器才有意义）
4. setRawReport(1)                             // 0x23 开私有输入报告
5. startBatteryPolling()                       // setInterval(pollBattery, 60000)
```

**如果你只想读电量，第 1 步 + 第 2a 步就够了**，不用读配置、不用开 RawReport。

---

## 7. Python 对照实现

```python
from gamesir import c3_protocol as p

p.build_baseinfo_query().hex()     # '0020000424' + 60 个 '00'
p.encode_frame(0x27, 0x01, bytes([2,255,1,0x78,0,100,100,4,0x80])).hex()
len(p.encode_frame(0x20, 0))       # 64
p.decode_frame(bytes.fromhex('0020000424' + '00'*60))
```

---

## 8. 与固件头文件里的 SAPJoy 指令集的关系（别混淆）

`evidence/08_gs_pc3_firmware_protocol.h` 是厂商另一套（较老/较底层的）命令表：

```c
GS_CMD_GetDeviceInfo = 1,   // 响应 SAPJOYUNI_DEVICEINFO { id, firmware[2], mac[6], battery, type }
```

它由 `sapjoyuniapis*.dll` 的 `SAPJoyUniDevice_GetDeviceInfo` 走 FFI 调用，
**内部同样是通过 HID 收发**（DLL 里能看到 `HidD_SetOutputReport` / `HidD_GetFeature` 等导入）。

而 C3/N3S 这类新机型走的是本文件描述的 `0x20~0x36` 私有帧。两者**不要混用**：
- C3 / N3S / Cyclone 3 → 用本文档的 64 字节帧
- T3Pro / T4NPro / T4N2 / N2S / T3XS / G7 系列 → 走 DLL 的 SAPJoy 接口

判断依据：`main.js` 设备配置里的 `HandleByDll` 字段。
C3 / N3S 是 `HandleByDll: false`（纯 HID），其余多为 `true`。
