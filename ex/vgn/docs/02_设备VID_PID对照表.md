# 02 · 设备 VID/PID/HID 通道对照表

> 完整 161 条机器可读数据：`data/device_table.json`（原样）、`tools/vgnhid/device_table.json`（规范化）。
> 生成脚本：`tools/gen_device_doc.py`

## 字段含义

| 字段 | 含义 |
|---|---|
| `vendorId` / `productId` | USB VID/PID（十进制，代码里就是十进制） |
| `usagePage` / `usage` | HID 顶层集合（Top-Level Collection）标识，WebHID filter 用；`0xFF00`~`0xFFFF` 是厂商自定义页 |
| `reportId` | 该设备自定义通道的 **output report id**，写 `sendReport(reportId, ...)` 的第一个参数 |
| `receiver` | `true` 表示这条 VID/PID 是 **2.4G 接收器**（dongle），`false` 是设备本体/有线直连 |
| `customDeviceType` | 决定用哪套协议实现（见 `01_概览与架构.md` 第 3 节） |
| `customDeviceController` | `deviceMouse` / `deviceKeyboard`，只用于 UI 分派 |
| `productName` | 客户端显示名（部分为空，靠 CID/MID 二次识别） |

## 关键 VID 段

| VID | 归属 |
|---|---|
| `0x3554` | VGN 早期鼠标（F1 SE / Y2 系列 / UFO） |
| `0x391D` | VGN 主力 VID（绝大多数新鼠标与键盘） |
| `0x3929`（372E）/ `0x25A2`（9981… 十进制 39297/14126） | Dragonfly King 专用段 |
| `0x320F` / `0x373B` | weisheng 方案键盘（V98Pro / S99 / VXE75 / N75 Pro / S87） |
| `0x258A` | beiying 方案键盘（V98Pro V3/V4/V87 V2/N75 V2/V108） |
| `0x3151` | rongyuan 方案键盘（Neon75 / Neon75 Air / Neon75 He / Extreme） |
| `0xA8A4` / `0xA8A5` | yjxkeyboard（N87，本体/接收器） |
| `0x1CA6` | Neon75 / Flash Extreme（sparklink 方案） |
| `0x3837` | Dragonfly3 SE |

## 完整表格

见同目录 `02a_设备表_鼠标.md`、`02b_设备表_键盘.md`（由 `tools/gen_device_doc.py` 从 `data/device_table.json` 生成，改数据后重跑即可）。

## 用法示例（第三方程序如何枚举）

```python
import hid
# 只按 VID/PID 过滤（最省事）
for info in hid.enumerate(0x391D, None):
    print(info['path'], info['product_string'], info['usage_page'], info['usage'])
```

WebHID 侧等价写法（网页客户端里就是这么做的）：

```js
const devices = await navigator.hid.requestDevice({
  filters: [{ vendorId: 0x391D, productId: 0x1001, usagePage: 0xFF01, usage: 16 }]
})
```

注意：Windows 上部分设备的自定义集合会被系统 HID 栈拆成多个 `mi_0X&col0Y` 子设备（客户端的 `deviceList` 里 Dragonfly King 就带 `path: "mi_02&col01"`），枚举时要按 `usagePage/usage` 再过滤一次，否则会打开到错误集合。
