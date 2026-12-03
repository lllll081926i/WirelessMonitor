# evidence/ 目录说明

这里存放**逆向证据原文**，用于复核 `docs/` 里的每一条结论。

| 文件 | 内容 | 来源 |
|---|---|---|
| `01_c3_enums.js` | 指令号/动作号/灯效模式/按键 ID 枚举 | `main.js` beautified 行 5205-5330（模块 r(48)） |
| `02_c3_codec.js` | 帧编解码 + 全部载荷编解码 | 行 16640-17240（模块 r(202)） |
| `03_c3_protocol_class.js` | `C3Protocol` 类 | 行 26310-26460（模块 r(334)） |
| `04_hid_channel.js` | `HidRequestChannel`：65 字节写/请求匹配/超时 | 行 17280-17400（模块 r(203)） |
| `05_lighting_feature.js` | UI↔协议灯效映射、左右分写逻辑 | 行 12999-13110（模块 r(150)） |
| `06_c3_device_config.js` | `createC3DeviceConfig`（pid/usagePage/HandleByDll） | 行 16524-16645（模块 r(201)） |
| `07_c3_dll_macro.js` | C3 宏录制走 DLL 的桥接 | 行 16333-16367（模块 r(195)） |
| `08_gs_pc3_firmware_protocol.h` | 厂商固件协议头（**源码级**） | `app/resources/dfu/gs_pc3.h` |
| `09_c3_proxy_battery_poll.js` | 电量轮询 + `loadProfile` | 行 27820-27960 |
| `10_reference_frames.txt` | 官方 JS 编码器跑出的标准报文（黄金向量） | 由 `refvec.js` 生成 |

## 关于 10 号文件（黄金向量）

`10_reference_frames.txt` 里的每一行都是**用官方 `encodeFrame`/`decodeBaseInfo` 逻辑**
（一比一移植到 Node）跑出来的。Python 侧 `tests/test_protocol.py::test_known_vectors`
逐条比对，确保两边字节完全一致。

## 关于 08 号文件（源码级证据）

`gs_pc3.h` 是厂商开发时**误打包进安装包**的固件协议头文件，里面有：

- `GS_CMD_*` 命令枚举（另一套 SAPJoy 指令集，`GetDeviceInfo` 响应含 `battery` 字节）
- 各种 `SAPJOYUNI_*` 结构体定义（灯具/摇杆/扳机/体感/校准）
- 按键枚举 `GS_B/GS_A/GS_Y/GS_X` 与摇杆内圈/外圈方向码

它**不是** C3 使用的 64 字节帧协议，但作为"厂商如何设计配置协议"的旁证极有价值：
- 印证了"电量是设备信息里的一个 u8 字节"这个设计
- 印证了灯光的 `brightness` 是分级档位而非连续值
- 给出了按键的官方编号（可用于解释 `0x2B` 映射里的 `map_key_id`）

## 如何自己重新抽取

见 `docs/09_reverse_notes.md` 第 6 节，5 分钟可复现。
