# VGN S99 无线键盘（weisheng 家族）

`VID 0x320F`，2.4G 接收器为 `PID 0x5088`，USB-C 有线为 `PID 0x5055`。

同一家族还包含：V98Pro / V98Pro V2 / S87 / VXE75 / N75 PRO / VXE V87。

## 一句话

命令请求（Output Report，report id `4`，7 字节）：

```
04 | 00 00 1A 06 00 00 00        ← GetBatterLevel = 26
```

应答（输入报文，hidapi 读到含 report id）：

```
04 00 00 1A 06 00 00 00 4F 00 00 00 …
│  │  │  │  │  │  │  │  └── raw[8] = 0x4F = 79%   ← 电量
│  │  │  │  │  │  │  └───── 恒为 0，不是电量
│  │  └──┴──┴──┴─────────── 请求回显
│  └────────────────────── 恒为 0x00，不能当命令判据
└───────────────────────── report id
```

## 三个必须知道的细节

### 1. 必须同时按 usage_page / usage 匹配集合

同一个 dongle 在系统里暴露 7 个 HID 集合：

```
pid=5088 up=0x0001 u=6    if=1     键盘
pid=5088 up=0x0001 u=6    if=0     键盘（另一个接口）
pid=5088 up=0x0001 u=128  if=1     系统控制
pid=5088 up=0x000C u=1    if=1     消费者控制
pid=5088 up=0xFF1C u=146  if=1  ← 只有这个能收发厂商命令
pid=5088 up=0x0001 u=0    if=1
pid=5088 up=0x0001 u=2    if=1
```

只按 VID/PID 筛会拿到 7 个，在错误的集合上调 `read()` 直接抛 `OSError: read error`。
**必须匹配 `usage_page == 0xFF1C && usage == 146`。**

### 2. 通道是 Output Report，不是 Feature Report

在 report id 4 上调 `get_feature_report` 会得到 `OSError: read error`。
必须用 `send_report` / `write`（Windows 上是 `WriteFile`）。

### 3. 这是 hidapi 与 WebHID 的差一字节问题

网页端 `new Uint8Array(e.data.buffer)` 里 `e.data` **不含 report id**，
所以网页代码写 `A[2] == 26` 判断命令、`A[7]` 取电量。
而 hidapi 的 `read()` **含** report id，直接照抄就会整体错位一字节：

| 判据 | 网页写法 | hidapi 正确写法 |
|---|---|---|
| 命令号 | `A[2] == 0x1A` | `raw[3] == 0x1A` |
| 电量 | `A[7]` | **`raw[8]`** |

照抄网页写法会导致「永远是 `no battery report`」或「永远读到 0%」。

## 电量语义

- 位置：`raw[8]`，值 `0..100`，单位 %
- **没有充电位、没有电压字段**。`raw[9]` 恒为 0，不能当「是否充电」
- 插 USB-C 时读数会偏高（边充边用导致电压抬升），但协议层无法确认是否在充电

本项目的做法是按连接方式推断：枚举到 `PID 0x5055`（有线通道）就是在充电。

## 休眠行为

键盘 2.4G 休眠时（约 1~2 分钟无按键），所有命令都回同一个错误码：

```
04 00 00 FF 06 00 00 00 …
        ↑
        raw[3] == 0xFF 表示固件/接收器拒绝执行
```

按一下键盘任意键，再发同样的命令就立即恢复：

```
04 00 00 1A 06 00 00 00 4A 00 00 00      ← 电量 74%
```

**`0xFF` 有两种含义**，排障时必须区分：

1. 键盘休眠（按一下就恢复）
2. 配置被写坏（按了也还是 `0xFF`，需要读功能块确认）

判据：先按一下键盘再重试；仍回 `0xFF` 才可能是真故障。

## 读取脚本

```bash
python read_battery.py
python read_battery.py --raw
python read_battery.py --list
```

脚本做的事：

1. 枚举 `VID 0x320F`，挑出 `usage_page == 0xFF1C && usage == 146` 的集合；
2. 有线通道（`PID 0x5055`）优先，其次 2.4G（`PID 0x5088`）；
3. 写 7 字节命令 `00 00 1A 06 00 00 00`（hidapi 会自动前置 report id）；
4. 读回输入报文，校验 `raw[3] == 0x1A`，取 `raw[8]`；
5. 若 `raw[3] == 0xFF`，报告「休眠」而不是把它当电量。

## 其它命令（同一条通道）

| cmd | 用途 |
|---|---|
| `3` | GetVersion |
| `5` | GetFunctionInformation（48 字节功能块，两包各 24） |
| `6` | SetFunctionInformation |
| `10` / `11` | Get / SetCustomLightEffect（逐键 RGB，每包 56 字节） |
| `13` | RestoreFactorySettings |
| `26` | GetBatterLevel |

命令帧格式（`createFullCommand`）：

```
[0]=0 [1]=0 [2]=cmd [3]=本包数据长度 [4]=偏移低 [5]=偏移高 [6]=0 [7..]=数据
直接（有线）补 0 到 63 字节；2.4G 补 0 到 31 字节；无校验和
```

`cmd` 为 1 / 2（QuickCommunicationStarts / End）时不补齐。
