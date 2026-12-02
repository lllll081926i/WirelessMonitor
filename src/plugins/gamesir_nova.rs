//! GameSir 超新星 / Super Nova（T4NPro，VID 0x3537，usagePage 0xFFA0）。
//!
//! 协议来源：[`ex/GameSir_C3_Reverse/supernova/README.md`] 与
//! [`ex/GameSir_C3_Reverse/supernova/docs/03_frame_format.md`]，
//! 全部结论都有真机报文佐证（`evidence/17_verified_traffic.md`）。
//!
//! ```text
//! 接口      usagePage 0xFFA0, usage 1, 输出 32 字节 / 输入 64 字节，无 Feature 通道
//! 请求      07 03 0A 01 00 … 00         ← 32 字节，后 28 字节补 0
//! 应答      06 0E 0A 01 <11B 结构体> …
//! 电量      整帧 [13]（0..100；255 = 充电中）
//! 结构体    { id, fw[2], mac[6], battery, type }，共 11 字节
//! ```
//!
//! **三个必踩的坑**（文档的记录，写错一律 `err=87`）：
//! 1. 输出 report id 是 `0x07`，不是 `0x00`；
//! 2. 帧头顺序是 `[len][cmd][sub]`，len 在前；
//! 3. 写入长度必须正好 32 字节。
//!
//! **这条固件没有校验和。** 另外空闲时该端点每秒会推约 290 帧 `06 00 00 …`，
//! 所以收到帧必须按 `report id + cmd + sub` 三条一起筛，不能只看 report id。

use std::time::{Duration, Instant};

use crate::hid::{self, HidCollection};
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};

const VID: u16 = 0x3537;

/// Super Nova / T4NPro / T3Pro 用的配置通道。
const USAGE_PAGE: u16 = 0xFFA0;
const USAGE: u16 = 1;

const REPORT_ID_OUT: u8 = 0x07;
const REPORT_ID_IN: u8 = 0x06;

/// GetDeviceInfo 的 cmd / sub。
const CMD_DEVICE_INFO: u8 = 0x0A;
const SUB_BUILTIN: u8 = 0x01;

/// 无实体按键的手柄转成「手柄」类别展示。
pub struct GameSirNova;

impl GameSirNova {
    pub const ID: &'static str = "gamesir-nova";

    fn channel<'a>(collections: &'a [HidCollection]) -> Option<&'a HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE && c.usage == USAGE)
    }
}

/// 解析应答，返回 `(电量原始值)`。
///
/// 只认「report id 0x06 + cmd 0x0A + sub 0x01」这一种帧，
/// 否则会把空闲噪声帧当成数据。
fn parse_reply(raw: &[u8]) -> Option<u8> {
    if raw.len() < 14 {
        return None;
    }
    if raw[0] != REPORT_ID_IN || raw[2] != CMD_DEVICE_INFO || raw[3] != SUB_BUILTIN {
        return None;
    }
    Some(raw[13])
}

impl BatteryPlugin for GameSirNova {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn display_name(&self) -> &'static str {
        "GameSir 超新星手柄"
    }

    fn kind(&self) -> Kind {
        Kind::Gamepad
    }

    fn matches(&self, collections: &[HidCollection]) -> bool {
        collections.iter().any(|c| {
            c.vid == VID && c.usage_page == USAGE_PAGE && c.usage == USAGE
        })
    }

    fn link(&self, _collections: &[HidCollection]) -> Link {
        Link::Receiver24G
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        let coll = GameSirNova::channel(probe.collections)?;

        let dev = hid::HidDev::open(coll)?;
        dev.flush();

        // 32 字节写入缓冲：07 03 0A 01 + 28 字节 0
        let mut buf = [0u8; 32];
        buf[0] = REPORT_ID_OUT; // report id
        buf[1] = 3; // len（含自身）
        buf[2] = CMD_DEVICE_INFO;
        buf[3] = SUB_BUILTIN;
        if !dev.write(&buf, 300) {
            // 写失败多半是手柄刚下线
            return None;
        }

        let deadline = Instant::now() + Duration::from_millis(1800);
        while Instant::now() < deadline {
            let remain = deadline.saturating_duration_since(Instant::now());
            let ms = remain.as_millis().max(1) as u32;
            match dev.read(ms) {
                Some(raw) => {
                    let Some(raw_battery) = parse_reply(&raw) else {
                        // 空闲噪声帧，继续等真正的应答
                        continue;
                    };
                    // 官方规则：255 = 充电中（固件不回百分比），>100 截到 100
                    if raw_battery == 255 {
                        return Some(
                            Reading::new(100)
                                .charging(true)
                                .note("充电中（固件不回百分比）"),
                        );
                    }
                    let percent = raw_battery.min(100);
                    return Some(Reading::new(percent));
                }
                // 读超时就下一轮
                None => continue,
            }
        }

        // 没有应答 = 手柄已下线/休眠，返回 None 让上层把它从列表里移除
        None
    }
}
