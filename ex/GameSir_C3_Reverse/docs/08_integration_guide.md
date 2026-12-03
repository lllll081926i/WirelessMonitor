# 08 · 第三方软件接入指南

> 目标：让任何语言、任何框架写的程序，都能独立读写 C3 的电量与灯光。
> 本文档只讲"怎么做"，协议细节见 01/02/04/06。

---

## 1. 接入前检查清单

- [ ] 手柄用 **USB 线直连** 或插好 **2.4G 接收器**（蓝牙见 `03_connection_modes.md`）
- [ ] **退出 GameSir Connect**（托盘也要退），否则 HID 接口被它反复读包
- [ ] 确认系统里能看到 `usagePage = 0xFF7A` 的接口
- [ ] 你的进程有 HID 读写权限（Windows 普通用户即可；Linux 需 `plugdev`/root；macOS 需输入监控权限视二进制签名而定）

枚举命令：

```bash
python3 python/scripts/discover.py
```

---

## 2. 三条硬约束（违反会失败）

| # | 约束 | 说明 |
|---|---|---|
| 1 | 帧必须 **64 字节**，写入时前置 1 字节 report id `0x00` → **共 65 字节** | 少一个字节设备不理你 |
| 2 | 请求必须 **串行** | 并发会让响应错配（官方用队列） |
| 3 | 响应必须 **按 `cmd + action` 匹配**，并校验累加和 | 不匹配就丢，别拿第一个包当答案 |

---

## 3. 最小实现（任何语言都能照抄）

```
FUNCTION read_battery():
    h = hid_open(usage_page=0xFF7A, usage=0x0001)
    hid_write(h, [0x00, 0x20, 0x00, 0x04, 0x24, 0x00 × 60])     # 65 B
    deadline = now() + 1.8s
    WHILE now() < deadline:
        buf = hid_read(h, 64, timeout)
        IF buf is empty: CONTINUE
        IF buf[0] == 0x00: buf = buf[1:]                         # 剥 report id
        IF buf[0] != 0x20: CONTINUE                              # 不是电量响应
        len = buf[2]
        IF (SUM(buf[0 : len-1]) & 0xFF) != buf[len-1]: CONTINUE  # 校验失败
        RETURN { battery: buf[21], usb: buf[22] != 0 }
    RAISE Timeout
```

`buf[21]` 就是 `buf[3+18]`（载荷起点 3 + 电量偏移 18）。

---

## 4. 各语言完整可运行示例

### 4.1 Python（本仓库，最完整）

```python
import sys
sys.path.insert(0, "python")
from gamesir import c3_hid

path = c3_hid.find_c3_paths()[0]
with c3_hid.C3Channel(path) as ch:
    info = ch.get_base_info()
    print(f"{info.battery}%  charging={info.charging}  fw={info.firmware_str}")
```

或直接用零依赖的编解码：

```python
from gamesir import c3_protocol as p
frame = p.build_baseinfo_query()          # 65 字节，直接写 HID
info  = p.decode_baseinfo(resp_data)      # resp_data 是响应载荷
print(info.battery)
```

### 4.2 Node.js / Electron（和官方同栈）

```js
const HID = require('node-hid');

const dev = HID.devices().find(d => d.usagePage === 0xFF7A && d.usage === 1);
if (!dev) throw new Error('未找到 C3 配置接口');
const h = new HID.HID(dev.path);

const frame = Buffer.alloc(65);
frame.set([0x00, 0x20, 0x00, 0x04, 0x24], 0);

const timer = setTimeout(() => { h.close(); throw new Error('timeout'); }, 1800);
h.write([...frame]);
h.on('data', raw => {
  let b = Buffer.from(raw);
  if (b[0] === 0x00) b = b.subarray(1);
  if (b[0] !== 0x20) return;
  const len = b[2];
  let sum = 0;
  for (let i = 0; i < len - 1; i++) sum = (sum + b[i]) & 0xFF;
  if (sum !== b[len - 1]) return;
  clearTimeout(timer);
  console.log('电量', b[21], 'USB', b[22]);
  h.close();
});
```

> Electron 里注意：主进程有权访问 HID，渲染进程默认没有。把这段放 main 里，用 IPC 暴露给界面。

### 4.3 C# / .NET（HidSharp）

```csharp
using HidSharp;

var dev = DeviceList.Local.GetHidDevices(0x3537)
    .FirstOrDefault(d => d.GetReportDescriptor().DeviceItems
                          .Any(i => i.Usage.Page == 0xFF7A && i.Usage.Id == 1));
if (dev == null) throw new Exception("未找到 C3 配置接口");

using var stream = dev.Open();
var write = new byte[65];
write[0] = 0x00; write[1] = 0x20; write[2] = 0x00; write[3] = 0x04; write[4] = 0x24;
stream.Write(write, 0, write.Length);

var buf = new byte[dev.MaxInputReportLength];
var deadline = DateTime.UtcNow.AddMilliseconds(1800);
stream.ReadTimeout = 500;
while (DateTime.UtcNow < deadline)
{
    int n;
    try { n = stream.Read(buf, 0, buf.Length); } catch (TimeoutException) { continue; }
    if (n <= 0) continue;
    int off = buf[0] == 0x00 ? 1 : 0;
    if (buf[off] != 0x20) continue;
    int len = buf[off + 2];
    int sum = 0;
    for (int i = 0; i < len - 1; i++) sum += buf[off + i];
    if ((sum & 0xFF) != buf[off + len - 1]) continue;
    Console.WriteLine($"电量 {buf[off + 21]}%  USB={buf[off + 22] != 0}");
    return;
}
throw new TimeoutException();
```

### 4.4 C / C++（hidapi）

```c
#include <hidapi/hidapi.h>

hid_device *open_c3(void) {
    struct hid_device_info *list = hid_enumerate(0x3537, 0);
    for (struct hid_device_info *d = list; d; d = d->next) {
        if (d->usage_page == 0xFF7A && d->usage == 0x0001) {
            hid_device *h = hid_open_path(d->path);
            hid_free_enumeration(list);
            return h;
        }
    }
    hid_free_enumeration(list);
    return NULL;
}

int read_battery(hid_device *h, int *battery, int *usb) {
    unsigned char out[65] = {0};
    out[0] = 0x00; out[1] = 0x20; out[2] = 0x00; out[3] = 0x04; out[4] = 0x24;
    if (hid_write(h, out, sizeof out) < 0) return -1;

    unsigned char in[64];
    for (int tries = 0; tries < 8; tries++) {
        int n = hid_read_timeout(h, in, sizeof in, 1800);
        if (n <= 0) return -2;
        int off = (in[0] == 0x00) ? 1 : 0;
        if (in[off] != 0x20) continue;
        int len = in[off + 2];
        unsigned sum = 0;
        for (int i = 0; i < len - 1; i++) sum += in[off + i];
        if ((sum & 0xFF) != in[off + len - 1]) continue;
        *battery = in[off + 21];
        *usb = in[off + 22] != 0;
        return 0;
    }
    return -3;
}
```

### 4.5 Go

```go
package main

import (
	"fmt"
	"github.com/sstallion/go-hid"
)

func main() {
	var target *hid.DeviceInfo
	hid.Enumerate(0x3537, 0, func(d *hid.DeviceInfo) error {
		if d.UsagePage == 0xFF7A && d.Usage == 1 {
			target = d
		}
		return nil
	})
	if target == nil {
		panic("no C3 config interface")
	}
	dev, err := hid.OpenPath(target.Path)
	if err != nil {
		panic(err)
	}
	defer dev.Close()

	out := make([]byte, 65)
	copy(out, []byte{0x00, 0x20, 0x00, 0x04, 0x24})
	if _, err := dev.Write(out); err != nil {
		panic(err)
	}

	buf := make([]byte, 64)
	for i := 0; i < 8; i++ {
		n, err := dev.ReadWithTimeout(buf, 1800*1e6)
		if err != nil || n == 0 {
			panic("timeout")
		}
		off := 0
		if buf[0] == 0x00 {
			off = 1
		}
		if buf[off] != 0x20 {
			continue
		}
		l := int(buf[off+2])
		sum := 0
		for j := 0; j < l-1; j++ {
			sum += int(buf[off+j])
		}
		if byte(sum&0xFF) != buf[off+l-1] {
			continue
		}
		fmt.Printf("battery=%d usb=%v\n", buf[off+21], buf[off+22] != 0)
		return
	}
	fmt.Println("no valid response")
}
```

---

## 5. 灯光接入补充

写灯光的 9 字节载荷：

```c
unsigned char light[9];
light[0] = 2;                       // type
light[1] = 0xFF;                    // index: 0左 1右 255全部
light[2] = 1;                       // mode: 1=单色 (协议值！界面值2)
light[3] = hue & 0xFF;              // hue LE
light[4] = (hue >> 8) & 0xFF;
light[5] = sat;                     // 0..100
light[6] = val;                      // 0..100
light[7] = brightness_gear;          // 0..4 = 百分比/25
light[8] = speed;                    // 0..255, 默认 128

uint8_t frame[64] = {0};
frame[0] = 0x27; frame[1] = 0x01; frame[2] = 9 + 4;
memcpy(frame + 3, light, 9);
uint8_t sum = 0;
for (int i = 0; i < frame[2] - 1; i++) sum += frame[i];
frame[frame[2] - 1] = sum;

uint8_t out[65] = {0};
memcpy(out + 1, frame, 64);
hid_write(h, out, 65);
```

**模式值对照（务必用协议值）**：

| 想设置 | 协议 mode |
|---|---|
| 关 | 0 |
| 单色 | 1 |
| 呼吸 | 2 |
| 彩虹 | 3 |
| Colorful | 4 |
| 跟随电量 | 5 |

---

## 6. 常驻服务怎么写（推荐结构）

```
┌──────────────────────────────┐
│ 采集线程                      │
│  open → 心跳 1s             │
│  每 60s：0x20 → 更新电量缓存 │
│  收到 0xF4/0xF6 → 更新缓存   │
└──────────┬───────────────────┘
           │ 线程安全快照
┌──────────▼───────────────────┐
│ 对外接口                      │
│  GET /battery → {"level":87} │
│  POST /light  → 写 0x27      │
└──────────────────────────────┘
```

要点：

- **一个进程独占**该 HID path；多进程请用本地 socket / IPC 共享。
- 断电/拔线后 `hid_read` 返回错误 → 关闭并按 2 s 间隔重连。
- 电量缓存加时间戳，超过 2 分钟未更新就主动查一次（不要只信缓存）。
- 不要在高频循环里查电量（官方 60 s，你 10 s 也够）。

---

## 7. 常见集成错误

| 错误写法 | 后果 | 正确做法 |
|---|---|---|
| 写 5 字节短包 | 无响应 | 写满 65 字节 |
| `frame[0] = 0x20`（把 cmd 当 report id） | 无响应 | `[0x00, 0x20, ...]` |
| 并发发请求 | 响应错配 | 串行队列 |
| 不校验累加和 | 把噪声当数据 | 校验失败丢弃 |
| `battery = buf[18]` | 少算 3 字节头 | `buf[21]` |
| 用 pid 唯一匹配 | 升级后找不到 | 用 usagePage |
| 以 `interface==2` 匹配 | Linux/macOS 上失效 | 用 usagePage |
| 用界面灯效值直接写 | 模式错乱 | 查 04 的映射表 |
| 每次查询都重开设备 | 慢且可能与官方抢占 | 保持长连接 |

---

## 8. 机器可读的协议描述

除了给人看的 Markdown，仓库根目录还有 **`protocol_spec.json`** ——
把帧格式、全部指令、字段偏移、灯效映射、时序常量、已知报文都写成了 JSON。

如果你的程序想在运行时"读懂协议"，或者要自动生成代码/校验报文，可以直接解析它：

```python
import json
spec = json.load(open("protocol_spec.json"))
print(spec["commands"]["0x20"]["frame_slices"]["battery_at_frame_offset"])   # 21
print(spec["known_frames"]["baseinfo_query"])                                # 0020000424
print(spec["device"]["match_rule"]["primary"])                               # usage_page == 0xFF7A
```

`python/tests/test_spec_consistency.py`（11 项）会校验这份 JSON 与实际代码实现不漂移：
改代码不改 JSON（或反之）会直接测试失败。

---

## 9. 给"读电量"这一件事的最小交付

如果你只想让第三方软件读电量，只需要：

1. 一个枚举函数（筛 `usagePage==0xFF7A && usage==1`）
2. 一个 65 字节写（`00 20 00 04 24` + 60 个 0）
3. 一个读循环（剥 id、校验、取 `[21]`）

不到 50 行，任何语言都行。其余内容都是可选增强。
