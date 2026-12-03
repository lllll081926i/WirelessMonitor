# code

## dareu950.py

纯协议库，只依赖 `hidapi`（可选：没装也能 import，做离线帧生成）。

**默认只读**：`A950.open()` 不带 `allow_write=True` 时，所有写 EEPROM 的方法抛
`PermissionError`。

### 关键 API

```python
build_frame(payload)                 # payload(≤15) -> 17 字节下行 feature report
parse_frame(frame, expect_id=0x08)   # 校验并返回 15 字节 body，校验错 -> None
parse_response(frame)                # 解析上行 input report（report id 0x09）
checksum(payload16)                  # (0x55 - sum) & 0xFF

make_command(cmd, data=b'')          # 通用命令帧
make_handshake()                     # 10 00 00 00 01
make_eeprom_write(addr, data, chunk=10)
make_eeprom_read(addr, length, chunk=10)   # 单包硬上限 10

encode_led_table(colors)             # [(R,G,B)…] -> R,G,B,0x55-R-G-B 串
decode_led_table(blob)               # 逆运算，校验错的组返回 (-1,-1,-1)
encode_led_mode_packet(mode, bright, speed, rgb, ci=0, c2=0)
decode_led_mode_block(blob)          # EE 0xA0 的 7 字节 -> 模式/颜色/校验
encode_dpi_table(dpis)               # [400,800,…] -> 4 字节/档

A950.open(prefer=None|'bt', allow_write=False)
A950.read_status()                   # Status(battery, charging, online, raw)
A950.is_online()                     # 命令 0x03 的在线位
A950.wait_online(seconds)            # 等设备在线（EEPROM 读的前置条件）
A950.read_eeprom(addr, length)       # 单包 ≤10，地址线性
A950.read_lighting(zones=True)       # Lighting 快照 + .describe()
A950.transact(payload, timeout, retries)  # 底层收发
A950.set_led(...) / .set_zones(...) / .set_dpi_table(dpis, addr=) / .write_eeprom(...)
```

常量：`VID=0x260D`、`PID_24G=0x1074`、`PID_ALT=0x1084`、`PID_ORDER`、
`USAGE_PAGE_CMD=0xFF02`、`USAGE_PAGE_RESP=0xFF01`、`REPORT_ID=0x08`、
`RESP_REPORT_ID=0x09`；EEPROM 地图见 `EE_*`。

### 写操作的护栏

* `set_zones()` 只接受 ≤8 个颜色（EE 0x60 是按键映射，不是色表）。
* `set_dpi_table()` 必须显式传 `addr=`（真实地址未确认）。
* 其它写方法一律要求 `allow_write=True`。

## cli.py

```
python cli.py status                     # 电量 + 充电 + 在线位（只读）
python cli.py battery --raw              # 原始 15 字节应答（只读）
python cli.py light [--raw] [--no-zones] [--wait N]   # 灯光现状（只读）
python cli.py probe                      # 列 HID 集合与通道（只读）
python cli.py dump --addr 0 --len 0x100 --out backup.bin [--wait N]
python cli.py frames                     # 不连设备

# 写入（必须 --allow-write）
python cli.py led --mode 4 --bright 8 --speed 5 --rgb 255,0,255 --allow-write
python cli.py onoff on --allow-write
python cli.py zones --color 255,0,0 --color 0,0,255 --allow-write
python cli.py dpi 400 800 --addr 0x?? --allow-write
python cli.py write --addr 0x2C --file led.bin --allow-write
```

`--bt` / `--allow-write` 既能放在子命令前，也能放在后面。
