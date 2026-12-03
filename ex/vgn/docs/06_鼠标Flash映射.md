# 06 · 鼠标 Flash 映射（`da` 家族，reportId 8）

> 目标设备：`vgn-y2` / `vgn-f1-pm`（Y2 Ultra/Master/Pro Max、F2 Master、F1 SE/MOBA…）
> 存储模型：设备内 **256 字节设置块**（`flashData` 数组前 256）+ **3955 传感器额外 48 字节**（偏移 6912）
> 读取：`ReadFlashData(8)` 每包 10 字节，从 0 读到 256（26 次）
> 写入：`WriteFlashData(7)` 每包 ≤10 字节

## 1. 完整偏移表

| 偏移 | 名称 | 长度 | 说明 |
|---|---|---|---|
| 0 | ReportRate | 1 | 回报率编码：`≤1000Hz → 1000/rate`；`>1000Hz → rate/1000*16` |
| 2 | maxDpiStage | 1 | DPI 档数（1..8） |
| 4 | CurrentDPI | 1 | 当前档（0-based） |
| 6 | XSpindown | 1 |  |
| 8 | YSpindown | 1 |  |
| 10 | LOD | 1 | 抬起高度档（3955 另查表） |
| 12 | DPIValue | 4×N | 每档 4 字节：`[xlo, ylo, (xh<<2)\|(yh<<6)\|ex\|(ex<<4), crc]` |
| 44 | DPIColor | 4×N | 每档颜色 `[r,g,b,crc]` |
| 76 | DPIEffectMode | 1 | DPI 指示灯模式 |
| 78 | DPIEffectBrightness | 1 | 16/30/60/90/128/150/180/210/230/255 |
| 80 | DPIEffectSpeed | 1 |  |
| 82 | DPIEffectState | 1 | 1=开 |
| 84 | RGB 块 | 4 | `setRGBColor(84, rgb)` |
| 88 | RGBEffect | 1 |  |
| 90 | RGBSpeed | 1 |  |
| 92 | RGBBright | 1 |  |
| 94 | 灯效省电 | 1 | `setMsLightPowerSave` |
| 96 | KeyFunction | 4×keysCount | `[type, addrHi, addrLo, cycle]` |
| 160 (0xA0) | **Light** | 7 | **`[mode, r, g, b, speed, brightness, crc]`** |
| 167 (0xA7) | **灯效总开关** | 1 | 1=开，0=关 |
| 169 | DebounceTime | 1 |  |
| 171 | MotionSync | 1 | 0/1 |
| 173 | SleepTime | 1 | 休眠档 |
| 175 | Angle | 1 | 角度捕捉 |
| 177 | Ripple | 1 |  |
| 179 | MovingOffLight | 1 | 移动时关灯 |
| 181 | PerformanceState | 1 | 0..2 |
| 183 | Performance | 1 | 性能时间 |
| 185 | SensorMode | 1 |  |
| 187 | RFTXTime | 1 | |
| 189 | AngleTune | 1 | 有符号 8 位角度微调 |
| 191 | AngleTuneState | 1 | 与 189 相加须 == 85 才有效 |
| 225 | SensorFPS20K | 1 | 与 226 相加须 == 85 才有效 |
| 227 | WheelDebounceTime | 2 | 与 228 相加须 == 85 才有效 |
| 229 | DebounceReleaseTime | 2 |  |
| 256 | ShortcutKey | 32×keysCount | 快捷键块 |
| 768 | Macro | 384×keysCount | 宏块 |
| 6912 | Sensor3955DPI | 6×N | 3955 专用 DPI 块 |

> "两字节相加 == 85" 是设备端的"字段存在性校验"：例如 `WheelDebounceTime` 只有 `flash[227]+flash[228]&0xFF == 85` 时才被认为有效，否则 UI 忽略该功能。写值时要写 `value` 和 `85-value` 两个字节 —— 这正是 `setDeviceEepromValue()` 做的事。

## 2. 单值写入（最常用）

```js
async setDeviceEepromValue(e, t) {
  let A = Uint8Array.of(7, 0, e>>8, e&0xFF, 2, 8, 77, 0,0,0,0,0,0,0,0, 0xEF);
  A[5] = t; A[6] = 85 - t;
  A[15] = this.getCrc(A) - this.reportId;
  await this.sendHidBuffer(A);
}
```

即：**一帧写 2 字节（值 + 反码）**。

Python：

```python
from vgnhid import transport, proto_ea
ch = transport.HidChannel(path, 8)
ch.send_report(proto_ea.cmd_write_value(proto_ea.FLASH['DebounceTime'], 8, 8), 8)
```

## 3. DPI 编码（两代传感器）

### 3.1 普通（4 字节/档，3311/3395/3950）

```js
o[0] = val & 0xFF;
o[1] = val2 & 0xFF;                       // Y 轴（X/Y 分离机型）
o[2] = ((val>>8)&3)<<2 | ((val2>>8)&3)<<6 | dpiEx | (dpiEx2<<4);
o[3] = getCrc(o);                         // 85 - sum(o[0..2]) & 255
```

`dpiEx` 是"指数"，由传感器区间表决定（`ca` 表）：

| 传感器 | 区间 | step | dpiEx |
|---|---|---|---|
| 3395 | 50..26000 | 50 | 0 |
| 3395 | 26100..52000 | 100 | 17 |
| 3950 | 50..30000 | 50 | 0 |
| 3950u | 50..42000 | 50 | 0 |
| 3955 | 1..42000 | 1 | 0 |
| 3955 | 42002..84000 | 2 | 17 |
| 3311 | 50..10000 | 50 | 0 |
| 3311 | 10100..12000 | 100 | 34 |
| 3311 | 12100..20000 | 100 | 17 |
| 3311 | 20200..24000 | 200 | 51 |

`val = dpi / 除数 − 1`（除数由区间索引决定：`t==3 → 4`，`t==1/2 → 2`，否则 `1`）；3311 还要再查 `values[]` 映射表（见 `data/enums.json` 之外的 `ca` 定义，原文在 `raw/pretty/web_index.pretty.js` 约 55770 行）。

### 3.2 3955（6 字节/档）

```js
s[0] = valX & 0xFF;
s[1] = (valX >> 8) & 0xFF;
s[2] = valY & 0xFF;
s[3] = (valY >> 8) & 0xFF;
s[4] = ((valX>>16)&3)<<2 | ((valY>>16)&3)<<6 | (exX&3) | ((exY&3)<<4);
s[5] = getCrc(s);
```

## 4. 按键功能块（96 起）

```
每个按键 4 字节：
[0] type      （见表 Aa）
[1] addrHi    （快捷键/宏的索引或地址高字节）
[2] addrLo    （低字节；宏模式下是循环次数）
[3] cycle     （宏循环次数）
```

`type` 表（`Aa`）：

| 值 | 含义 | 值 | 含义 |
|---|---|---|---|
| 0 | 禁用 | 6 | 宏 |
| 1 | 鼠标键 | 7 | 回报率切换 |
| 2 | DPI 切换 | 8 | 灯光切换 |
| 3 | 左右滚 | 9 | Profile 切换 |
| 4 | 火力键 | 10 | DPI 锁定 |
| 5 | 快捷键 | 11 | 上下滚 |
| 256 | 左键 | | |

## 5. 快捷键块（256 起，每键 32 字节）

`setMsShortcutKey(e, keys)` 的原文构造（**这是精确格式**）：

```
i[0] = 2 * keys.length                  // 总字节数
// 按下序列
for k in keys:  i += [0x80 | k.type, k.value & 0xFF, (k.value >> 8) & 0xFF]
// 抬起序列（倒序）
for k in reversed(keys): i += [0x40 | k.type, k.value & 0xFF, (k.value >> 8) & 0xFF]
i += [0, 0]                             // 结尾占位
i[last] = getCrc(i)                     // 85 - sum(i[0..len-2]) & 255
setDeviceEepromArray(256 + 32*keyIndex, i)
```

- `0x80` = 按下标志，`0x40` = 抬起标志，低 6 位是 `type`（`Aa` 枚举）
- `value` 是 HID Usage Code（见 `14_按键编码表.md`），小端 16 位
- 抬起序列必须**倒序**，否则设备会漏键

## 6. 宏块（768 起，每键 384 字节）

```
[t+0]            名称长度 n（1..30）
[t+1 .. t+30]    名称（UTF-8）
[t+31]           上下文条数 c（0..70）
[t+32 + 5*i]     动作字节：bit6..7 = 状态（2→0 视为按下），bit0..3 = 类型
[t+32 + 5*i + 1..2]  值（小端 16 位）
[t+32 + 5*i + 3..4]  延迟（小端 16 位，ms）
```

解析原文：

```js
let e = flash[t + 32 + 5*A], i = e >> 6; i = i===2 ? 0 : 1;
{ status: i, type: e & 15, value: (flash[..+2]<<8)+flash[..+1], delay: (flash[..+3]<<8)+flash[..+4] }
```

## 7. 完整读取流程（第三方复刻）

```python
flash = bytearray(256)
for addr in range(0, 256, 10):
    ch.send_report(proto_ea.cmd_read_flash(addr, 10, 8), 8)
    resp = ch.read(16, 200)
    p = proto_ea.parse_input(resp, 8)
    if p['cmd'] == 8 and p['addr'] == addr:
        flash[addr:addr + p['length']] = p['data']

light = proto_ea.light_frame_from_flash(flash)
# {'mode':.., 'color':(r,g,b), 'speed':.., 'brightness':.., 'enabled':..}
```

一次完整读 = 26 帧，客户端在 `getOnlineInterval()` 里只在**首次连接**做一次，之后靠 `ReadFlashData` 的单点回读（`updateMouseInfo` 监听 addr==0/4/76/160 的数据自动刷新）。

## 8. 恢复出厂

```js
let t = Uint8Array.of(9,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0xEF);
t[15] = getCrc(t) - reportId;
await device.sendReport(reportId, t);       // ClearSetting
// 等 300ms ×4，再重读 Flash
```
