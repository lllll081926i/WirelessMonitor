# 04 · 灯光报文（灯效内容）

> 来源：`evidence/02_c3_codec.js`（`encodeLight`/`decodeLight`）、`evidence/05_lighting_feature.js`（UI↔协议映射）。
> 这两个函数是官方原文，字段偏移逐字节对齐。

---

## 1. 一句话

灯光挂在 `cmd = 0x27 (Light)` 下，`action` 决定读/写/复位，**载荷固定 9 字节**：

```
[0] type        2 = 彩色灯（RGB 灯带/灯环）
[1] index       0 = 左灯   1 = 右灯   255 = 全部
[2] mode        协议层灯效模式（见下表）
[3:5] hue       u16LE，色相 0..359
[5] saturation  0..100
[6] value       0..100
[7] brightness  0..4   ← 界面百分比 / 25
[8] speed       0..255
```

整帧：`27 01 0D <9 字节> <校验>`，写入时前缀 `00`，共 65 字节。

---

## 2. 三种动作

| 动作 | action | 载荷 | 说明 |
|---|---|---|---|
| 读当前灯效 | `0x00` Query | 空 | 回 9 字节同结构 |
| 写灯效 | `0x01` Write | 9 字节 | 回 9 字节（设备实际生效值） |
| 复位灯效 | `0x02` Reset | 空 | 恢复固件默认 |

```js
async getLight()  { return decodeLight((await this.request(Light, Query)).data); }
async setLight(e) { return decodeLight((await this.request(Light, Write, encodeLight(e))).data); }
async resetLight(){ return decodeLight((await this.request(Light, Reset)).data); }
```

---

## 3. 模式映射（关键：界面值与协议值不是一回事）

官方 `lightingFeature` 里有两套枚举：

```js
// 界面层（renderer / 用户看到的选项）
const c = {
  Disabled: 0,
  FollowBattery: 1,
  SingleColor: 2,
  Breathing: 3,
  Rainbow: 4
};

// 协议层（写进 0x27 载荷 [2] 的值）
C3_LIGHT_MODE = {
  Disabled: 0,
  SingleColor: 1,
  Breathing: 2,
  Rainbow: 3,
  Colorful: 4,
  FollowBattery: 5
};
```

双向映射表（原文）：

```js
f = { 0:0, 1:5, 2:1, 3:2, 4:3 }          // UI → 协议
p = { 0:0, 1:2, 2:3, 3:4, 4:4, 5:1 }     // 协议 → UI（Colorful 并入 Rainbow）
```

| 界面值 | 界面含义 | 协议值 `payload[2]` |
|---|---|---|
| 0 | 关闭 | **0** Disabled |
| 1 | 跟随电量 | **5** FollowBattery |
| 2 | 单色 | **1** SingleColor |
| 3 | 呼吸 | **2** Breathing |
| 4 | 彩虹 | **3** Rainbow |
| — | （界面无此项） | **4** Colorful（读回时按 Rainbow 显示） |

> ⚠️ 最容易错的地方：以为"单色 = 1"直接写 1，结果写成 Breathing。
> **单色对应协议值 1 没错，但界面值 2 才对应协议值 1** —— 别把两套混着用。

---

## 4. 亮度：0..4 档，不是百分比

```js
// encodeLight
brightness: Math.round(clamp(n.brightness, 0, 100, 100) / 25)     // 0..4
// decodeLight
brightness: clamp(25 * e.brightness, 0, 100, t.light.brightness)  // 0..100
```

| 界面 % | 写入值 |
|---|---|
| 0 | 0 |
| 1–12 | 0（四舍五入） |
| 13–37 | 1 (25%) |
| 38–62 | 2 (50%) |
| 63–87 | 3 (75%) |
| 88–100 | 4 (100%) |

即固件只有 **5 档亮度**（0/25/50/75/100%）。想要"平滑调光"是做不到的，这是硬件限制。

---

## 5. 左右灯独立控制

`payload[1] = index`：

- `0` → 只写左灯
- `1` → 只写右灯
- `255` → 全部（左右同色）

**单色模式下官方是分两次写的**：

```js
write: async ({ protocol, profile, lightIndex }) => {
  if (lightIndex !== undefined && lightIndex !== 255) {
    await protocol.setLight(encodeLight(profile.Light, lightIndex));       // 只写一侧
  } else if (profile.Light.light.mode === c.SingleColor) {
    await protocol.setLight(encodeLight(profile.Light, 0));                // 先左
    await protocol.setLight(encodeLight(profile.Light, 1));                // 再右
  } else {
    await protocol.setLight(encodeLight(profile.Light));                   // index=255
  }
}
```

**为什么单色要分两次？** 因为单色模式下固件对 `index=255` 的处理在不同版本上不一致，
官方选了最保险的"左右各写一次"。做第三方软件时建议照抄这个逻辑。

而**非单色**（呼吸/彩虹/跟随电量）用 `index=255` 一次写就行 ——
这些模式本来就是整机同步。

---

## 6. 颜色：HSV，不是 RGB

载荷里是 **H(0..359) / S(0..100) / V(0..100)**，不是 RGB 三元组。

RGB → HSV 换算（标准公式）：

```python
import colorsys
h, s, v = colorsys.rgb_to_hsv(r/255, g/255, b/255)
hue, sat, val = round(h*360) % 360, round(s*100), round(v*100)
```

HSV → RGB（用于和 `0xF6` 上报比对）：

```python
r, g, b = colorsys.hsv_to_rgb(hue/360, sat/100, val/100)
```

常用色参考：

| 颜色 | H | S | V |
|---|---|---|---|
| 红 | 0 | 100 | 100 |
| 橙 | 30 | 100 | 100 |
| 黄 | 60 | 100 | 100 |
| 绿 | 120 | 100 | 100 |
| 青 | 180 | 100 | 100 |
| 蓝 | 240 | 100 | 100 |
| 紫 | 270 | 100 | 100 |
| 品红 | 300 | 100 | 100 |
| 白 | 0 | 0 | 100 |
| 关 | 0 | 0 | 0 |

---

## 7. 速度（`payload[8]`）

- 范围 `0..255`
- 官方默认 `128`
- 只对动态灯效（呼吸 2 / 彩虹 3 / Colorful 4）有意义；静态单色时忽略
- 官方 UI 用 `speed` 直接透传（`clamp(e.speed, 0, 255, 128)`），UI 上的滑杆通常映射到 0..255

---

## 8. 完整报文示例

### 8.1 读灯光

```
写: 00 27 00 04 2B
读: 27 00 0D 02 FF 01 78 00 64 64 04 80 <cks>
              │  │  │  └──┬─┘ │  │  │  └─ speed=0x80=128
              │  │  │     │   │  │  └──── brightness=4 (100%)
              │  │  │     │   │  └─────── value=100
              │  │  │     │   └────────── saturation=100
              │  │  │     └────────────── hue=0x0078=120 (绿)
              │  │  └──────────────────── mode=1 (SingleColor)
              │  └─────────────────────── index=255 (全部)
              └────────────────────────── type=2 (彩色灯)
```

### 8.2 写"全灯纯红，100% 亮度"

```
写: 00 27 01 0D 02 FF 01 00 00 64 64 04 80 83
```

逐字节：`00`=report id，`27`=Light，`01`=Write，`0D`=13（9+4），
`02`=type，`FF`=index all，`01`=mode SingleColor，`00 00`=hue 0(红)，
`64`=sat 100，`64`=val 100，`04`=bright 4，`80`=speed 128，`83`=checksum。

### 8.3 写"彩虹，75% 亮度，中速"

```python
from gamesir import c3_protocol as p
st = p.light_from_ui(mode_ui=4, brightness_percent=75, speed=128)
p.build_light_write(st)
# hue/sat/val 在彩虹模式下被固件忽略，但仍需填合法值
```

### 8.4 写"左灯绿、右灯蓝"

```python
left  = p.light_from_ui(mode_ui=2, hue=120, index=0)    # 左=绿
right = p.light_from_ui(mode_ui=2, hue=240, index=1)    # 右=蓝
ch.set_light(left)
ch.set_light(right)
```

---

## 9. 回读确认：`0xF6` 灯珠上报

写完灯效后，设备会持续上报 `0xF6 RgbColorReport`，内容是**每颗灯珠实际的 RGB 值**：

```
F6 <count> <R G B> <R G B> ...
```

- `count` = 灯珠数量（C3 为 6，官方 `handleRgbReport` 只取前 6 颗：`e.rgb.slice(0, 6)`）
- 每颗 3 字节，顺序 R→G→B
- **不需要请求**，固件主动推（有些固件需要先 `0x23 RawReport` 开启）

官方解析：

```js
function me(e) {
  const t = y(e), r = u(t, 1);                       // count
  const n = Math.floor(Math.max(0, t.length - 2) / 3);
  const i = Math.min(r, n);
  const a = [];
  for (let e = 0; e < i; e++) {
    const r = 2 + 3 * e;
    a.push({ r: u(t, r), g: u(t, r + 1), b: u(t, r + 2) });
  }
  return { kind: "rgbReport", command: 0xF6, rgbNum: r, rgb: a, raw: t };
}
```

**用途**：验证"我写的颜色到底生效了没有"。因为固件可能对 HSV 做 gamma 校正、
或受亮度档位影响，实际 RGB 与你算出来的会略有差异 —— 以 `0xF6` 为准。

```bash
python3 scripts/light.py --dump
# 已开启 RawReport，抓 2 秒 0xF6/0xF4 上报…
#   灯珠 6 颗: [{'r':255,'g':0,'b':0}, {'r':255,'g':0,'b':0}, ...]
```

---

## 10. 各机型的灯光差异

| 机型 | 灯效特性 | 备注 |
|---|---|---|
| C3 / Cyclone 3 | 完整（6 灯珠，左右分区，5 模式） | 本文档基准 |
| N3S | 只有开/关（覆盖 `lightingFeature`） | 见下 |
| 其它（走 DLL） | 各有各的 `SAPJOYUNI_LIGHTPARAM` 结构 | 不适用本文档 |

N3S 的特殊实现（`main.js` 里直接覆盖了灯光 feature）：

```js
{
  property: "Light",
  async reset({ protocol }) { await protocol.resetLight(); },
  async read({ protocol, profile }) {
    t.Light = decodeLight(await protocol.getLight(), t.Light);
    t.Light.light = { mode: t.Light.light.mode === 0 ? 0 : 2, brightness: 100, speed: 50 };
  },
  async write({ protocol, profile }) {
    await protocol.setLight({ ...encodeLight(t.Light),
      type: 0, 
      mode: t.Light.light.mode === 0 ? C3_LIGHT_MODE.Disabled : C3_LIGHT_MODE.SingleColor,
      brightness: 4, speed: 50 });
  }
}
```

即 N3S **只区分"亮/灭"**，`type` 固定 0，亮度固定 4，速度固定 50。
如果你的设备是 N3S，写灯只要 `mode=0 或 1`（协议值），其余字段填上面这些固定值即可。

---

## 11. Python 用法

```bash
cd python

# 读
python3 scripts/light.py --get

# 单色红
python3 scripts/light.py --mode 2 --rgb 255 0 0

# 呼吸蓝，75% 亮度
python3 scripts/light.py --mode 3 --hue 240 --bright 75

# 彩虹，快
python3 scripts/light.py --mode 4 --speed 220 --bright 60

# 跟随电量
python3 scripts/light.py --mode 1

# 关灯
python3 scripts/light.py --mode 0

# 只改左灯
python3 scripts/light.py --mode 2 --hue 120 --index 0

# 写完抓灯珠确认
python3 scripts/light.py --mode 2 --rgb 0 255 0 && python3 scripts/light.py --dump
```

---

## 12. 排错

| 现象 | 原因 | 处理 |
|---|---|---|
| 写了没变化 | 用了界面值当协议值写（如模式 2 写成协议 2=呼吸） | 用 `light_from_ui()` 或查第 3 节表 |
| 颜色不对（偏色） | HSV 的 V 与 brightness 叠加 | 两者都会影响亮度，注意别把 V 设 100 又设 brightness 4 期待"更亮" |
| 单色只亮一边 | 用了 `index=0/1` 只写了一侧 | 单色模式按官方做法左右各写一次，或 `index=255` |
| 亮度看不出 5 档差别 | 固件只支持 5 档，属正常 | — |
| 写完全黑 | `mode=0` 或 `value=0` 或 `brightness=0` | 检查三个字段 |
| `0xF6` 抓不到 | 没开 RawReport / 固件不支持推送 | 先 `set_raw_report(1)` |
| 彩虹模式颜色无意义 | 彩虹忽略 hue/sat/val | 正常 |
