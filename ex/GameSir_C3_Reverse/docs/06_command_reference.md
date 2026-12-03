# 06 · 全部指令与载荷布局

> 100% 来自 `evidence/01_c3_enums.js` + `evidence/02_c3_codec.js`（官方原文）。
> 所有多字节整数均为 **小端 (LE)**。

---

## 0. 通用约定

- 帧：`[cmd][action][length][data...][checksum]`，补齐到 64 字节，写入时前缀 `0x00`。
- `length = len(data) + 4`。
- 下文表格里的「载荷」即 `data`（不含 cmd/action/length/checksum）。
- 响应载荷一般与请求同构；纯动作类指令响应为 1 字节 `result`（0 = 成功）。

---

## 1. 指令号总表

| 指令 | cmd | 十进制 | 有读 | 有写 | 有复位 | 用途 |
|---|---|---|---|---|---|---|
| BaseInfo | `0x20` | 32 | ✅ | — | — | **电量**、MAC、固件版本、日期 |
| Heartbeat | `0x21` | 33 | — | notify | — | 心跳，1 s 一次 |
| EnterUpgrade | `0x22` | 34 | — | ✅ | — | 进 DFU（危险） |
| RawReport | `0x23` | 35 | — | ✅ | — | 开/关 `0xF4` 实时上报 |
| ChargeSleep | `0x24` | 36 | ✅ | ✅ | — | 休眠时间 / 底座充电 |
| Calibration | `0x25` | 37 | ✅ | ✅ | — | 校准（危险） |
| ReportRate | `0x26` | 38 | ✅ | ✅ | — | 回报率 Hz |
| Light | `0x27` | 39 | ✅ | ✅ | ✅ | **灯光** |
| Vibration | `0x28` | 40 | ✅ | ✅ | ✅ | 震动档位 / 测试 |
| DpadDiagonalLock | `0x29` | 41 | ✅ | ✅ | — | 十字键斜向锁 |
| FineCalibration | `0x2A` | 42 | ✅ | ✅ | — | 精细校准（危险） |
| KeyMapping | `0x2B` | 43 | ✅ | ✅ | ✅ | 单键映射 |
| Motion | `0x2C` | 44 | ✅ | ✅ | ✅ | 体感 |
| Stick | `0x2D` | 45 | ✅ | ✅ | ✅ | 摇杆曲线/死区 |
| StickCenter | `0x2E` | 46 | ✅ | ✅ | — | 摇杆中心偏移 |
| Macro | `0x2F` | 47 | ✅ | ✅ | ✅ | 宏 |
| Trigger | `0x30` | 48 | ✅ | ✅ | ✅ | 扳机曲线 |
| DpadStickSwap | `0x31` | 49 | ✅ | ✅ | — | 十字键/摇杆互换 |
| ProfileSwitch | `0x32` | 50 | ✅ | ✅ | select | 配置槽切换/选中 |
| ProfileName | `0x33` | 51 | ✅ | ✅ | — | 配置名（32 字节） |
| ComboKeyTurbo | `0x34` | 52 | ✅ | ✅ | — | 组合键连发 |
| KeyMappingBatch | `0x35` | 53 | — | ✅ | — | 批量映射 |
| DongleVersion | `0x36` | 54 | ✅ | — | — | 接收器固件版本 |
| *PrivateInputReport* | `0xF4` | 244 | — | — | — | 上报：实时键值/摇杆 |
| *KeyMappingBatchReport* | `0xF5` | 245 | — | — | — | 上报：映射变化 |
| *RgbColorReport* | `0xF6` | 246 | — | — | — | 上报：灯珠实际颜色 |

---

## 2. 动作号

```js
C3_ACTION = {
  Query: 0,                    // 读
  Notify: 0,                   // 心跳用（同 0）
  Write: 1,                    // 写
  Reset: 2,                    // 复位
  Test: 3,                     // 震动测试
  StartRecording: 3,           // 宏：开始录制
  StopRecording: 4,            // 宏：停止录制
  RecordingCompleted: 5,       // 宏：录制完成（上报）
  SelectProfileDataAccess: 2   // 配置：选中槽位（同 Reset 的值！）
}
```

⚠️ 注意 `Reset` 和 `SelectProfileDataAccess` **都是 2**，`Test` 和 `StartRecording` **都是 3**。
同一个数值在不同指令下含义不同 —— 判断时必须以 `(cmd, action)` 组合为准。

---

## 3. 逐条载荷布局

### 3.1 `0x20` BaseInfo（读电量）

**请求载荷**：空（0 字节）→ `length = 4`

**响应载荷**（31 字节）：

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8[6] | MAC |
| 6 | u16 | hardwareVersion |
| 8 | u16 | bluetoothVersion |
| 10 | u16 | firmwareVersion（BCD，见 3.1.1） |
| 12 | u16 | 年 |
| 14 | u8 | 月 |
| 15 | u8 | 日 |
| 16 | u16 | protocolVersion |
| 18 | u8 | **battery（0..100）** |
| 19 | u8 | **usbConnected（0/1）** |
| 20 | u8 | deviceId |
| 21 | u8 | jointlyFlag |
| 22 | u8 | systemLayout |
| 23 | u8[8] | UUID |

**3.1.1 固件版本 BCD 解码**

```js
formatFirmwareVersion = function(e) {
  if (!Number.isInteger(e) || 0 > e || 65535 < e) return "0.00";
  for (let t = 0; 16 > t; t += 4)
    if (9 < (15 & e >> t)) return "0.00";              // 任一 nibble > 9 → 无效
  return `${10*(15&e>>12)+(15&e>>8)}.${(10*(15&e>>4)+(15&e)+"").padStart(2,"0")}`;
}
```

即每个 nibble 是一位十进制数：`0x0110` → `1.10`，`0x1100` → `11.00`。

---

### 3.2 `0x21` Heartbeat

载荷空。`action = 0 (Notify)`。**只发不等响应**。

---

### 3.3 `0x23` RawReport（开关实时上报）

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | enable（1 开 / 0 关） |

响应：`{enable}`。

---

### 3.4 `0x24` ChargeSleep

请求：

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | sleep_time_min（分钟） |
| 1 | u8 | charge_base_enable（底座充电 0/1） |

响应：同上两字段。

---

### 3.5 `0x25` Calibration

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | cal_type |
| 1 | u8 | cal_action |

响应（3 字节）：

| off | 字段 |
|---|---|
| 0 | cal_type |
| 1 | cal_state |
| 2 | result |

---

### 3.6 `0x26` ReportRate

| off | 类型 | 字段 |
|---|---|---|
| 0 | u16 | rate_hz |

响应：`{rate_hz}`。

---

### 3.7 `0x27` Light（灯光）

**载荷 9 字节**（详见 `04_lighting.md`）：

| off | 类型 | 字段 | 范围 |
|---|---|---|---|
| 0 | u8 | type | 2 = 彩色灯 |
| 1 | u8 | index | 0 左 / 1 右 / 255 全部 |
| 2 | u8 | mode | 0 Disabled / 1 Single / 2 Breathing / 3 Rainbow / 4 Colorful / 5 FollowBattery |
| 3 | u16 | hue | 0..359 |
| 5 | u8 | saturation | 0..100 |
| 6 | u8 | value | 0..100 |
| 7 | u8 | brightness | 0..4 |
| 8 | u8 | speed | 0..255 |

---

### 3.8 `0x28` Vibration

**写配置**（6 字节）：

| off | 字段 | 范围 |
|---|---|---|
| 0 | left_grip_level | 0..4 |
| 1 | right_grip_level | 0..4 |
| 2 | left_trigger_level | 0..4 |
| 3 | right_trigger_level | 0..4 |
| 4 | left_trigger_mode | 0..2 |
| 5 | right_trigger_mode | 0..2 |

**测试震动**（`action = 3`，6 字节）：

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | left_grip_strength |
| 1 | u8 | right_grip_strength |
| 2 | u8 | left_trigger_strength |
| 3 | u8 | right_trigger_strength |
| 4 | u16 | duration_ms |

响应：1 字节 `result`（0 成功）。

---

### 3.9 `0x29` / `0x31` 单字节开关

DpadDiagonalLock / DpadStickSwap 都是 `{enable: u8}`。

---

### 3.10 `0x2A` FineCalibration

请求 3 字节：

| off | 字段 |
|---|---|
| 0 | fine_action |
| 1 | cal_port |
| 2 | target_step |

响应 3 字节：`cal_state, left_step_state, right_step_state`。

---

### 3.11 `0x2B` KeyMapping（10 字节）

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | key_id |
| 1 | u8 | mapping_id（0..3，实际生效的映射个数） |
| 2,4,6 | u8×2 | map[0..2]：每项 `{map_mode, map_key_id}` |
| 8 | u8 | turbo_times（0..30） |
| 9 | u8 | toggle |

`map_mode` 含义（逆向自 `encodeMap`/`decodeMap` 与 UI 映射）：

| map_mode | 含义 |
|---|---|
| 0 | 空/不映射 |
| 4 | Shift（特殊模式，`map_key_id` 表示 toggle） |
| 其它 | 键值 ID（见 `C3_KEY_ID` 与 keyboard 表） |

---

### 3.12 `0x2C` Motion（52 字节）

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | imu_type |
| 1 | u8 | open_way |
| 2 | u8[3] | bind_key（默认 255 = NC） |
| 5 | u8 | axis |
| 6 | u8 | rocker |
| 7 | u8[8] | Dpad_inner_map（4 × {map_mode,map_key_id}） |
| 15 | u8 | joy_sens |
| 16 | u8 | mouse_sens |
| 17 | u8 | overlay_region |
| 18 | u8 | y_div_x |
| 19 | u16 | deadzone |
| 21 | u16 | side_deadzone |
| 23 | u16 | anti_deadzone |
| 25 | u16 | anti_side_deadzone |
| 27 | u8 | curve_type |
| 28 | u8 | curve_rate |
| 29 | u8[20] | curve_point（5 × {x:i16LE, y:i16LE}） |
| 49 | u8 | roll_axis_rev |
| 50 | u8 | yaw_axis_rev |
| 51 | u8 | vertical_rev |

---

### 3.13 `0x2D` Stick（55 字节）

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | type（0 左 / 1 右） |
| 1 | u8 | resolution |
| 2 | u8 | map_type |
| 3 | u8 | overlay_region |
| 4 | u8[8] | Dpad_outer_map（4 项） |
| 12 | u8[8] | Dpad_inner_map（4 项） |
| 20 | u8 | sensitivity |
| 21 | u8 | y_div_x |
| 22 | u16 | deadzone |
| 24 | u16 | side_deadzone |
| 26 | u16 | anti_deadzone |
| 28 | u16 | anti_side_deadzone |
| 30 | u8 | curve_type |
| 31 | u8 | curve_rate |
| 32 | u8[20] | curve_point（5 点） |
| 52 | u8 | x_axis_rev |
| 53 | u8 | y_axis_rev |
| 54 | u8 | outerring |

---

### 3.14 `0x2E` StickCenter（3 字节）

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | joystick_id |
| 1 | i8 | offset_x |
| 2 | i8 | offset_y |

响应必须 3 字节且 `data[0] == joystick_id`，否则抛 `Invalid C3 stick center response`。

---

### 3.15 `0x2F` Macro

**查询步骤**（2 字节）：`{macro_id, step_index}` → 响应 12 字节步骤。

**写步骤**（12 字节）：

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | macro_id |
| 1 | u8 | step_index |
| 2 | u8 | step_count |
| 3 | u8 | trigger_mode |
| 4 | u8 | loop_enable |
| 5 | u16 | loop_interval_ms |
| 7 | u8 | key_code |
| 8 | u16 | interval_time_ms |
| 10 | u16 | duration_time_ms |

**录制开关**（1 字节）：`{macro_id}`，`action = 3 开始 / 4 停止`。

**清空**：`action = 2 (Reset)`，载荷 `{macro_id}`。

**录制完成上报**：`action = 5`，载荷 `{macroId, result, stepCount}`（3 字节），整帧 7 字节。

---

### 3.16 `0x30` Trigger（16 字节）

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | trigger_id |
| 1..10 | u8×10 | curve_point（5 × {x,y}，各 u8） |
| 11 | u8 | curve_type |
| 12 | u8 | curve_rate |
| 13 | u8 | quick_mode（扳机锁/微动） |
| 14 | u8 | press_point |
| 15 | u8 | release_point |

查询用 1 字节 `{trigger_id}`。

---

### 3.17 `0x32` ProfileSwitch

| action | 载荷 | 说明 |
|---|---|---|
| 0 Query | 1 字节 | 读当前槽（响应 1 字节 `cfg_idx`） |
| 1 Write | 1 字节 | 切到该槽 |
| 2 Select | 1 字节 | 选中该槽做后续配置读写 |

`cfg_idx`：0..3 = Profile1..4，4 = Shift。

响应校验：`len == 1 && data[0] <= 4`，否则抛 `Invalid C3 profile switch response`。

---

### 3.18 `0x33` ProfileName（33 字节）

| off | 类型 | 字段 |
|---|---|---|
| 0 | u8 | cfg_idx |
| 1 | char[32] | UTF-8 名字，不足补 `\0` |

响应解析：去掉 `\0` 并 `trim()`。

---

### 3.19 `0x34` ComboKeyTurbo（1 字节）

`{turbo}`。响应 `{turbo}`。

---

### 3.20 `0x35` KeyMappingBatch

请求载荷：**变长 u8 数组**（每个元素被 clamp 到 0..255）。

响应：1 字节 `{ack}`。

---

### 3.21 `0x36` DongleVersion

请求空载荷，响应 2 字节 u16LE：接收器固件版本。

C3 侧格式化（`dongleConfig.getDongleVersion`）：

```js
function(e) {                       // e = u16
  if (!Number.isInteger(e) || 0 > e || 65535 < e) return "";
  const t = Buffer.alloc(2);
  t.writeUInt16LE(e, 0);
  return t.toString("hex");          // 返回 4 位十六进制字符串，如 "0a0b"
}
```

失败时回落：读 USB `release` 字段，格式化成 `XX.YY`。

---

## 4. 上报帧（`0xF4` / `0xF5` / `0xF6`）

见 `07_input_reports.md`。

---

## 5. 安全边界

以下指令**会改变设备持久状态**，调试时避免误发：

| 指令 | 风险 |
|---|---|
| `0x22` EnterUpgrade | 直接进 DFU，手柄变砖风险（断电即砖） |
| `0x25` Calibration / `0x2A` FineCalibration | 校准失败会导致摇杆/扳机偏移 |
| `0x2B`/`0x2C`/`0x2D`/`0x30` 写 | 覆盖用户配置，且固件**立即保存** |
| `0x2F` Macro 写 | 覆盖宏 |
| `0x33` ProfileName 写 | 覆盖配置名 |

读类（`0x20`、`0x27 action0`、`0x36`）与灯光写（`0x27 action1`）是安全的、可随时改回的。

---

## 6. 最小可用子集（只读电量 + 控灯）

```
0x20 / action 0   ← 电量
0x27 / action 0   ← 读灯
0x27 / action 1   ← 写灯
0xF6（被动）      ← 灯珠回读
```

这 4 条不依赖任何前置状态，是第三方软件接入的最小集。
