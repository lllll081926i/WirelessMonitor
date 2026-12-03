# 设备协议示例

这里放三台设备的**最小可读协议说明 + 零依赖读取脚本**，方便：

- 想自己写上位机/插件的人照着抄；
- 想加新设备的人对照格式；
- 怀疑程序读数不对的人自己验证一遍。

每台设备一个目录，内容结构一致：

```
<device>/
├── README.md            帧格式、字段、踩坑点
└── read_battery.py      只读电量，只用 Python 标准库 + hidapi
```

脚本依赖：`pip install hidapi`（Windows 上是 `pip install hidapi`，Linux 上是 `pip install hidapi` 或 `python3-hid`）。

> 全部脚本**只发送查询命令**，不写任何配置。运行前请关闭厂商驱动软件（它会独占 HID 接口）。

| 目录 | 设备 | VID:PID | 电量来源 |
|---|---|---|---|
| [`dareu-a950/`](dareu-a950/) | 达尔优 A950 无线鼠标 | `260D:1074` | 命令 `0x04` 应答 `body[5]` |
| [`vgn-s99/`](vgn-s99/) | VGN S99 无线键盘（weisheng 家族） | `320F:5088` / `320F:5055` | 命令 `26` 应答 `raw[8]` |
| [`gamesir-nova/`](gamesir-nova/) | GameSir 超新星手柄 | `3537:103E` | 命令 `0x0A/0x01` 应答 `raw[13]` |

三个脚本都支持同样的参数：

```bash
python read_battery.py            # 读一次
python read_battery.py --raw      # 附带原始帧
python read_battery.py --list     # 只列接口，不发任何命令
```
