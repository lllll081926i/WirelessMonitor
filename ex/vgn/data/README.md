# data · 机器可读数据

| 文件 | 内容 | 怎么用 |
|---|---|---|
| `device_table.json` | 161 条设备（原样导出客户端 `deviceList`） | 按 VID/PID 查 `usagePage`/`usage`/`reportId`/`customDeviceType` |
| `product_table.json` | CID/MID → 产品名（8 组 153 条） | 握手拿到 cid/mid 后定名 |
| `cidmid_series.json` | MID → 系列归属（y2/f2/y2master/...） | 判断同系列共用的能力位 |
| `battery_matrix.json` | 14 个家族的电量读取方法 | 直接照抄命令与字段 |
| `protocol_spec.json` | 17 个家族的协议元数据（通道/长度/CRC/字段偏移） | 生成代码的输入 |
| `enums.json` | 26 组协议枚举 | 命令码/模式号/按键类型 |
| `light_modes_all.json` | 每个家族的灯效模式编号 + 中文名 | 调灯时选 `mode` |
| `keycode_table.json` | 103 条 HID Usage ↔ Windows VK | 写快捷键/宏 |
| `frames_web.tsv` | 169 条原始帧构造（含所属方法名与行号） | 需要精确字节时对照 |
| `frames_app.tsv` | 17 条（Electron 版差异项） | 同上 |
| `kc2_commands.json` | vgn-kc2 家族 `方法 → reportId/cmd` | 该家族命令速查 |
| `jsc_strings.txt` | 主进程 V8 字节码里的符号 | 参考（未反编译） |

这些文件都由 `tools/` 下的脚本从 `raw/pretty/*.js` 自动生成，改 JS 后可重跑。
