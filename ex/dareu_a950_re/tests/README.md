# tests

## test_frames.py

纯离线：库生成的帧必须等于 `evidence/frames.md` 里记录的真实字节。
不依赖 unicorn。

```
python tests/test_frames.py     # 当前 17 项全 PASS
```

## test_readonly_real.py

**真机帧重放**：所有输入都是从本机 A950 上行通道（usage_page 0xFF01，
report id 0x09）原样抓下来的字节，抓取过程只用命令 0x03/0x04/0x08，
没写过任何 EEPROM（见 `evidence/readonly-probe.log`）。
覆盖：应答解析、电量、在线位、EEPROM 分块读、地址线性、长度上限、
离线时返回 None、灯光主控块解码、8 分区色表解码、编码往返、只读护栏、
`read_lighting` 端到端。

```
python tests/test_readonly_real.py    # 当前 13 项全 PASS
```

## test_oracle.py

**跨校验**：把库生成的每一帧再喂回厂商自己的打包函数 `0x449630`
（unicorn 模拟），要求输出与库逐字节一致；另外把 UI 模式 1..7 的
LED 主控块与 `ApplyProfile`（`0x40FEE6`）分支的实测输出比对。

需要 `3_emu/`（unicorn + pefile）。

```
python tests/test_oracle.py     # 15 帧 + 7 模式
```

## probe_readonly.py

**真机只读探测**：连上鼠标，只用命令 0x03/0x04/0x08，打印电量、在线位、
EEPROM 单包长度上限、关键地址快照、完整 0x0000..0x00FF 快照，
并把结果写入 `evidence/readonly-probe.log` 与 `evidence/eeprom_readonly.bin`。

```
python tests/probe_readonly.py
```

鼠标休眠时 EEPROM 读会全部失败（命令 0x08 无应答）—— 先动一下鼠标。

