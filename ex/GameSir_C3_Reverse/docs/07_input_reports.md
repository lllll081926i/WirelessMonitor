# 07 · 上报帧：0xF4 实时输入 / 0xF5 映射 / 0xF6 灯珠

> 来源：`evidence/02_c3_codec.js` 的 `decodePrivateInputReport` / `decodeRgbReport` / `decodeKeyMappingBatchReport`。

这三条是**设备主动上报**，不需要请求（`0xF4` 需先 `0x23` 开启）。

---

## 1. `0xF4` PrivateInputReport —— 实时按键 / 摇杆

### 1.1 开启方式

```
写: 00 23 01 05 01 2A      # RawReport enable = 1
关: 00 23 01 05 00 29
```

官方在 `loadProfile()` 末尾会 `await setRawReport(1)`。

### 1.2 帧校验（这条最特殊）

```js
if (t[0] === 0xF4) {
  if (38 > t.length || 0 !== t[1] || 38 !== t[2]) return null;   // 必须长度正好 38
  let e = 0;
  for (let r = 0; 37 > r; r++) e = 255 & e + t[r];               // 前 37 字节累加
  return e === t[37] ? _e(t) : null;                             // 第 38 字节是校验
}
```

- `t[1]` 必须 = 0
- `t[2]` 必须 = 38（不是普通帧的 `长度+4` 语义，这里 length 就是整帧长）
- 校验 = `sum(t[0..36]) & 0xFF`，放在 `t[37]`

### 1.3 载荷布局（共 38 字节，含 1 字节 cmd）

| off | 类型 | 字段 | 说明 |
|---|---|---|---|
| 0 | u8 | command | 固定 0xF4 |
| 1 | u8 | action | 固定 0 |
| 2 | u8 | length | 固定 38 |
| 3 | u8 | reserved | |
| 4 | u32 | key | 按键位图 |
| 8 | i16 | lx | 左摇杆 X |
| 10 | i16 | ly | 左摇杆 Y |
| 12 | i16 | rx | 右摇杆 X |
| 14 | i16 | ry | 右摇杆 Y |
| 16 | u8 | lt | 左扳机 |
| 17 | u8 | rt | 右扳机 |
| 18 | u8 | profileNum | 当前配置槽（也用作 profileChecksum） |
| 19 | u8 | recordKey | 宏录制键（23=FL1, 24=FR1） |
| 20 | u16 | softwareVersion | |
| 22 | i16 | lxRaw | 左摇杆原始 X（未映射） |
| 24 | i16 | lyRaw | |
| 26 | i16 | rxRaw | |
| 28 | i16 | ryRaw | |
| 30 | u8 | ltRaw | |
| 31 | u8 | rtRaw | |
| 32 | u32 | keyRaw | 原始按键位图（未映射） |
| 36 | u8 | changeSum | 变化累计（用于判断是否有变化） |
| 37 | u8 | checksum | |

> 官方 `dealProfileChanged()` 用 `e[18]`（profileChecksum）变化来判断"用户在手柄上切了配置"，
> 然后重新加载 profile。`dealGamepadKeyState()` 用 `e[20..21]` 读无线下的手柄固件版本。

### 1.4 Python

```python
f = p.decode_frame(raw)
if f and f.kind == "inputReport":
    print(f.input["lx"], f.input["ly"], f.input["lt"], f.input["key"])
```

---

## 2. `0xF5` KeyMappingBatchReport

上报某键的映射发生了变化（用户在手机 App / 手柄上改了映射）。

```js
function ge(e) {
  const t = y(e), r = t.slice(1, 11);
  return { kind: "keyMappingReport", command: 0xF5, mapping: Y(r), raw: t.slice(0, 11) };
}
```

载荷（10 字节，`t[1..10]`）结构与 `0x2B` 的响应完全一致：

| off | 字段 |
|---|---|
| 0 | key_id |
| 1 | mapping_id |
| 2,4,6 | map[0..2] = {map_mode, map_key_id} |
| 8 | turbo_times |
| 9 | toggle |

---

## 3. `0xF6` RgbColorReport —— 灯珠实际颜色

### 3.1 结构

```
F6 <count> <R G B> <R G B> ... 
```

- `count` = 灯珠数量（`t[1]`）
- 之后每 3 字节一颗：R, G, B
- 解析时 `count` 会被 clamp 到实际可用字节数：`min(count, (len-2)/3)`

### 3.2 用途（重要）

这是**唯一能确认真实灯效**的手段：

- 你写的是 HSV + 5 档亮度；
- 固件内部会做 HSV→RGB、gamma、亮度缩放；
- 实际点亮的 RGB 只有 `0xF6` 能告诉你。

官方 `handleRgbReport` 只取前 6 颗（C3 的灯珠数）：

```js
handleRgbReport(e) {
  this.lastRgbLeds = e.rgb.slice(0, 6).map(e => ({ R: e.r, G: e.g, B: e.b }));
  dispatch("updateDeviceProperties", { deviceId: this.path, state: { rgbLeds: this.lastRgbLeds } });
}
```

### 3.3 Python

```python
f = p.decode_frame(raw)
if f and f.kind == "rgbReport":
    print(f.rgb_num, f.leds)     # 6 [{'r':255,'g':0,'b':0}, ...]
```

```bash
python3 scripts/light.py --dump
```

---

## 4. 上报与请求的区分

`decode_frame()` 的处理顺序（与官方一致）：

```
1. 剥 report id（如果 t[0]==0 且 t[1] 是已知指令）
2. t[0] == 0xF6 → 按 RGB 上报解析
3. t[0] == 0xF4 → 校验 len/action/length + 累加和，失败返回 None
4. t[0] == 0xF5 → 按映射上报解析
5. 其它 → 按标准响应帧解析（length 字段 + 校验）
```

第三方软件收到数据时，**必须先判 `cmd` 再解**，不要拿 `0xF4` 的字节当 `0x20` 的载荷读。

---

## 5. 实测样例（结构示例）

### 5.1 `0xF4`（38 字节）

```
F4 00 26 00 0F 00 00 00 64 00 32 00 C8 FF 80 00 00 40 01 00 0B 0A ...
│  │  │  │  └──┬──┘ └──┬──┘ └──┬──┘ └──┬──┘ │  │  │  │  └──┬──┘
│  │  │  │     │       │       │       │    │  │  │  │     └ softwareVersion 0x0A0B
│  │  │  │     │       │       │       │    │  │  │  └ recordKey = 0
│  │  │  │     │       │       │       │    │  │  └── profileNum = 1
│  │  │  │     │       │       │       │    │  └───── rt = 0
│  │  │  │     │       │       │       │    └──────── lt = 0
│  │  │  │     │       │       │       └───────────── ry = -128 (0xFF80)
│  │  │  │     │       │       └───────────────────── rx = 200
│  │  │  │     │       └───────────────────────────── ly = 50
│  │  │  │     └───────────────────────────────────── lx = 100
│  │  │  └─────────────────────────────────────────── reserved = 0
│  │  └────────────────────────────────────────────── length = 38
│  └───────────────────────────────────────────────── action = 0
└──────────────────────────────────────────────────── cmd = 0xF4
```

### 5.2 `0xF6`（6 灯珠全红）

```
F6 06 FF 00 00 FF 00 00 FF 00 00 FF 00 00 FF 00 00 FF 00 00
      └─灯1─┘ └─灯2─┘ └─灯3─┘ └─灯4─┘ └─灯5─┘ └─灯6─┘
```

---

## 6. 什么时候需要开 RawReport

| 需求 | 需要 `0x23`? |
|---|---|
| 读电量 | ❌ |
| 读写灯光 | ❌（`0xF6` 多数固件自动推） |
| 实时按键/摇杆监视 | ✅ 必须先开 |
| 判断用户在手柄上切了配置 | ✅（靠 `e[18]`） |
| 宏录制状态监视 | ✅（靠 `e[19]`） |

关掉能省带宽：`00 23 01 05 00 29`。
