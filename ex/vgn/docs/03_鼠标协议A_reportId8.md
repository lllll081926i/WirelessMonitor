# 03 · 鼠标协议 A（`vgn-y2` / `vgn-f1-pm`，reportId 8）

> 实现类：`class da`（`raw/classes/web/da@55847.js`）
> 覆盖设备：飞龙 Y2 Ultra / Y2 Master / Y2 Pro Max / F2 Master、F1 SE / F1 MOBA 等 3554 与部分 391D 设备
> 代码库：`tools/vgnhid/proto_ea.py`

## 1. 帧格式（16 字节，定长）

```
偏移  内容
 0    command
 1    0x00 固定
 2    addr >> 8
 3    addr & 0xFF
 4    length / 参数
 5..14  payload（最多 10 字节）
 15   CRC = (85 - (sum(frame[0..14]) & 0xFF) - reportId) & 0xFF
```

写入方式：`device.sendReport(8, frame)`（Windows 上等价 `HidD_SetOutputReport`，含 report id 前缀）。

**校验原文（`da.getCrc`）**

```js
getCrc(e) { let t = 0; for (let A = 0; A < e.length - 1; A++) t += e[A]; return (t &= 255), (t = 85 - t), t; }
sendCommand(cmd) { ...; t[15] = this.getCrc(t) - this.reportId; ... }
```

注意 `getCrc` 只累加到 `len-2`，所以第 15 字节本身不参与计算；再减去 `reportId`（=8）。

## 2. 命令表（`ea` 枚举，完整见 `12_协议枚举全集.md`）

| 命令 | 值 | 方向 | 语义 |
|---|---|---|---|
| `EncryptionData` | 1 | 写→读 | 握手，返回 CID/MID/type |
| `PCDriverStatus` | 2 | 写 | 告知设备"驱动在线"（`value[0]`: 0/1） |
| `DeviceOnLine` | 3 | 写→读 | 查询在线，`resp[5]==1` 在线 |
| **`BatteryLevel`** | **4** | 写→读 | **读电量** |
| `DongleEnterPair` | 5 | 写 | 让接收器进入配对 |
| `GetPairState` | 6 | 写→读 | 配对状态 |
| `WriteFlashData` | 7 | 写 | 写 Flash（10 字节/包） |
| **`ReadFlashData`** | **8** | 写→读 | **读 Flash（10 字节/包）** |
| `ClearSetting` | 9 | 写 | 恢复出厂 |
| `GetCurrentConfig` | 14 | 写→读 | 读当前 profile |
| `SetCurrentConfig` | 15 | 写 | 切 profile / 写配置块 |
| `ReadVersionID` | 18 | 写→读 | 读固件版本 |
| `Set4KDongleRGB` | 20 | 写 | 4K 接收器 RGB |
| `Get4KDongleRGBValue` | 21 | 写→读 | 读 4K 接收器 RGB |
| `SetLongRangeMode` | 22 | 写 | 长续航模式 |
| `GetLongRangeMode` | 23 | 写→读 | 读长续航模式 |
| **`SetDongleRGBBarMode`** | **24** | 写 | **接收器灯条** |
| `GetDongleRGBBarMode` | 25 | 写→读 | 读接收器灯条 |
| `GetDongleVersion` | 29 | 写→读 | 接收器固件版本 |
| `MusicColorful` / `MusicSingleColor` | 176 / 177 | 写 | 音乐律动（多彩/单色） |
| `WriteKBCIdMID` / `ReadKBCIdMID` | 240 / 241 | 写/读 | 写/读键盘 CID MID |

## 3. 读电量（完整时序，照抄客户端）

```js
// 1) 先问在线
await sendCommand(3);              // DeviceOnLine
if (receivedData[5] !== 1) return; // 不在线（休眠/未连接）
// 2) 再问电量
await sendCommand(4);              // BatteryLevel
// 3) 输入报告解析
level    = receivedData[5];        // 0..100
charging = receivedData[6] === 1;
voltage  = (receivedData[7] << 8) + receivedData[8];   // mV
```

客户端还用电压做了一次"平滑估算"（`Yi` 对象）：电压 → 电量查表 `Ki = [3050,3420,3480,...,4110]`，再和上报的 `level` 做加权融合，并用 `localStorage` 缓存 `bat_<addr>` 用于修正。**第三方程序直接取 `receivedData[5]` 就够**；需要更准可用 `voltage`。

## 4. 灯效（主灯）

灯效存储在设备 Flash 的固定区，客户端是**读整块 Flash → 改字节 → 写回**：

```
Flash 偏移 160 (0xA0)：mode, r, g, b, speed, brightness, crc
Flash 偏移 167 (0xA7)：总开关 1/0
```

`setMsLight()` 原文逻辑：

```js
let e = Uint8Array.of(0,0,0,0,0,0,0);
e[0] = lightMode;                       // 灯效模式
e[1..3] = rgb;                          // 颜色
e[4] = speed;                           // 0..9
e[5] = brightness;                      // 0..9
e[6] = crc7(e);                         // 85 - sum(e[0..5]) & 255
await setDeviceEepromArray(160, e);     // 写 7 字节
```

`setDeviceEepromArray(addr, data)` 会按 10 字节切包，每包一帧 `WriteFlashData`：

```
[7, 0, addr>>8, addr&0xFF, n, d0..d9, 0,0,0,0, crc]
```

`setMsLightMode(mode)`：
- `mode == 0` → 只写 `Flash[167] = 0`（关灯）
- `mode != 0` → 先写 `Flash[167] = 1`，再写 160 区

DPI 指示灯是另一块：

```
Flash 76  DPIEffectMode
Flash 78  DPIEffectBrightness   (UI 1..10 → 16,30,60,90,128,150,180,210,230,255)
Flash 80  DPIEffectSpeed
Flash 82  DPIEffectState  (1=开)
Flash 44 + 4*i  DPI 档位颜色 [r,g,b,crc]
```

## 5. 灯效模式编号（`Xs`，鼠标主灯，21 种 + 关闭）

| 值 | 名称 | 值 | 名称 |
|---|---|---|---|
| 0 | 自定义（逐键） | 11 | 光谱 |
| 1 | 单色呼吸 | 12 | 微波徐徐 |
| 2 | 静态 | 13 | 果冻雨 |
| 3 | 单色风车 | 14 | 不期而遇 |
| 4 | 流光 | 15 | 星光 |
| 5 | 旋转太极 | 16 | 单色旋转 |
| 6 | 光谱呼吸 | 17 | 单点亮 |
| 7 | 随波逐流 | 18 | 十字架 |
| 8 | 流星赶月 | 19 | 单色涟漪 |
| 9 | 旋转雷达 | 20 | 彩色涟漪 |
| 10 | 静态波浪 | 21 | 关闭 |

侧灯（`qs`，仅部分设备）：`0=波纹, 1=光谱循环, 2=光谱, 3=常亮, 4=呼吸, 5=关闭`。

完整可读数据：`data/light_modes_all.json`（键 `Xs` / `qs`）。

## 6. 其它常用项

| 项目 | Flash 偏移 | 值域 |
|---|---|---|
| 回报率 | 0 | `1000/rate`（≤1000Hz）或 `rate/1000*16`（2K/4K/8K） |
| DPI 档数 | 2 | 1..8 |
| 当前档 | 4 | 0-based |
| DPI 值 | 12 + 4*i | 4 字节块 `[xlo, ylo, (xh<<2)\|(yh<<6)\|dpiEx\|(dpiEx<<4), crc]` |
| 3955 传感器 DPI | 6912 + 6*i | 6 字节块（X/Y 22 位 + 指数） |
| LOD | 10 | 传感器相关（见 `na` 表） |
| 去抖 | 169 | ms |
| 滚轮去抖 | 227 | ms，双字节和需 = 85 |
| MotionSync | 171 | 0/1 |
| 休眠时间 | 173 | 档位索引 |
| 角度捕捉 | 175 | 0/1 |
| Ripple | 177 | 0/1 |
| 移动关灯 | 179 | 0/1 |
| 性能模式 | 181 | 0..2 |
| 角度微调 | 189 | 有符号 8 位 |
| 20K FPS | 225 | 0/1 |
| 按键功能 | 96 + 4*i | `[type, hi, lo, cycle]` |
| 快捷键块 | 256 + 32*i | 每键 32 字节 |
| 宏块 | 768 + 384*i | 每键 384 字节（`[nameLen][name≤30][ctxCount][ctx*5]`） |

按键类型（`Aa`）：`0=禁用,1=鼠标键,2=DPI切换,3=左右滚,4=火力键,5=快捷键,6=宏,7=回报率切换,8=灯光切换,9=profile切换,10=DPI锁定,11=上下滚,256=左键`。

## 7. 发送/接收注意事项

1. **必须等响应**。`sendHidBuffer` 会重发 5 次，每次等 `receivedData[1]===1` 或前 3（读 Flash 时 5）字节回显一致：
   ```js
   let a = 3; if (e[0] == 8) a = 5;
   for (let A = 0; A < a; A++) { if (this.receivedData[1] === 1) {ok} if (e[A] !== this.receivedData[A]) {fail} }
   ```
   → 第三方实现建议：写命令后 `read()` 直到 `resp[1]==1` 或超时 200 ms。
2. 读 Flash 每包 10 字节，读 256 字节需要 26 次（客户端就是 `do…while (t < 256)`）。
3. 3955 传感器的 DPI 另存于 `6912` 起的 48 字节。

## 8. Python 用法

```python
from vgnhid import transport, proto_ea

ch = transport.HidChannel(path, 8)
ch.send_report(proto_ea.cmd_online(8), 8)          # 先问在线
ch.send_report(proto_ea.cmd_battery(8), 8)         # 再问电量
print(proto_ea.parse_input(ch.read(16, 200), 8))   # {'level':..,'charging':..,'voltage':..}

# 设灯：常亮红色，亮度 3，速度 2
ch.send_report(proto_ea.cmd_set_light(1, 255, 0, 0, 2, 3, 8), 8)
# 关灯
ch.send_report(proto_ea.cmd_write_value(167, 0, 8), 8)
```
