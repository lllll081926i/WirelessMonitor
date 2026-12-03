# 2.4G 与蓝牙：差异与设备枚举

## 结论

**报文协议完全相同，但一个 PID 下有多个 HID 集合，必须挑对两个。**

| 项 | 2.4G 接收器 | 蓝牙 |
|---|---|---|
| USB PID | `0x1084`（Cfg.ini 的 `PID`） | `0x1074`（Cfg.ini 的 `PID2`） |
| 实测枚举到的 product_string | `2.4G Wireless Receiver` | — （本机未验证） |
| 命令下行集合 | `usage_page 0xFF02`, 17B Feature | 假定相同 |
| 应答上行集合 | `usage_page 0xFF01`, 17B Input | 假定相同 |

> **真机实测的重要修正**：本机枚举到的 `VID_260D&PID_1074` 复合设备，
> `product_string` 显示的就是 `2.4G Wireless Receiver`（厂商 `Compx`）。
> 也就是说 **`0x1074` 在本机的实际角色是 2.4G 接收器**，
> 与 `Cfg.ini` 的 `PID=0x1084` / `PID2=0x1074` 命名顺序不一致。
> 因此库把两个 PID 都试（`PID_ORDER = (0x1074, 0x1084)`），靠只读探针决定用谁。

## 单一 PID 下的 8 个 HID 集合（真机枚举）

```
usage_page  usage  报表能力              用途
0x0001      2      Input  8B            鼠标
0x0001      6      Input  8B            键盘
0x0001      128    Input  2B            系统控制
0x000C      1      Input  3B            消费者控制
0xFF03      0      Input  8B            厂商自定义（输入 8B）
0xFF04      2      Feature 8B           厂商自定义（Feature 8B）
0xFF01      0      Input  17B    ← 应答上行（report id 0x09）
0xFF02      2      Feature 17B   ← 命令下行（report id 0x08）
```

`HidP_GetCaps` 的 `FeatureReportByteLength` / `InputReportByteLength` 正好是 `0x11`，
这正是 `OemDrv` 在 `0x410870` 处的筛选条件。

## 枚举逻辑（OemDrv.exe）

```
0x40C3F0  FindDev()
  ├─ 读 VID / PID / PID2 到 0x5EED7C / 0x5EED7E / 0x5EED80
  ├─ 0x4107A0 → SetupDiGetClassDevs(HID GUID) → 枚举所有 HID 接口
  ├─ 0x4359D0 用 StrStrIW 比较两种路径串：
  │      "USB#VID_260D&PID_1084"
  │      "USB#VID_260D&PID_1074"
  ├─ 命中后 0x410870 打开，用 HidP_GetCaps 检查
  │      InputReportByteLength  == 0x11 (17)
  │      OutputReportByteLength == 0x11
  │  → 失败则关掉句柄继续找下一个
  ├─ 0x40C5E5：下发 17 字节 feature（report id 8, b1=3）确认是 A950
  └─ 成功后 0x435A94/AAB1 打印 "Device IN" / "Device OUT"，
     0x7364 记 5，0x7364 区分 IN/OUT 两个 collection
```

**关键点：`Device IN` 和 `Device OUT` 是两条不同的 HID 路径**（`0x7364` 记的就是这个），
`0x7398` 存下行句柄，应答从另一条路径读（`0x4483B0` 的 `ReadFile` 分支）。
原实现把两者当成同一条路径，是 `read_status()` 在真机上失效的根因。

## 本库的对应实现

```python
A950.open()                 # 按 usage_page 自动挑 0xFF02（下行）+ 0xFF01（上行）
A950.open(prefer='bt')      # 只影响 PID 尝试顺序
A950.open(allow_write=True) # 允许写 EEPROM（默认只读）
```

挑选顺序：

1. 用 `hid.enumerate(VID, PID)` 拿到该 PID 下所有集合
2. 按 `usage_page == 0xFF02` 取下行集合、`usage_page == 0xFF01` 取上行集合
3. 打开两个句柄，上行句柄 `set_nonblocking(True)`
4. 发一条**只读**电量查询 `0x04` 做探针，读到合法回帧才算成功

`usage_page` 取不到的平台（部分 Linux/macOS hidapi 后端）会退化为两两组合探测，
探测同样只用只读命令，不会写任何东西。

## 其它平台注意事项

* **Linux（hidraw）**：`hid_read` 返回的 buffer 可能**不含 report id**，
  需要在 `hidapi` 侧用 `hid_get_feature_report` 语义区分。
  `parse_response()` 已做兜底：带 `0x09` 前缀按完整 17B 解析，
  不带前缀时按“15B body + 1B 校验”再试一次。
* **蓝牙（BLE-HID over GATT）**：部分系统的 BLE 栈不支持 17 字节 Feature Report。
  若 `send_feature_report` 抛异常，先确认该集合的 `FeatureReportByteLength` 确实 ≥ 17。
  本机未验证，见 `docs/unknowns.md` 第 6 条。
* **多设备**：`Cfg.ini` 的 `GoWithNoDev=0` + `tc_msg36`“检测到多个设备，
  请只保留一个设备连接到PC”——官方在检测到多设备时不做自动选择。
