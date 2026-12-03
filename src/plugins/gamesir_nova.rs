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
//! 所以协议层把 `report id + cmd + sub` 三条一起筛，只比 report id 会把噪声当数据。

use crate::hid::HidCollection;
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};
use crate::probe::{self, Exchange};
use crate::proto::gamesir;

const VID: u16 = 0x3537;

/// Super Nova / T4NPro / T3Pro 用的配置通道。
const USAGE_PAGE: u16 = 0xFFA0;
const USAGE: u16 = 1;

pub struct GameSirNova;

impl GameSirNova {
    pub const ID: &'static str = "gamesir-nova";

    fn channel(collections: &[HidCollection]) -> Option<&HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE && c.usage == USAGE)
    }

    fn ask(probe: &Probe<'_>, timeout_ms: u64) -> Option<probe::Response> {
        let coll = GameSirNova::channel(probe.collections)?;
        let ex = Exchange::output(coll, timeout_ms);
        Some(probe::transact(&ex, || gamesir::build().to_vec(), |raw| {
            gamesir::parse(raw)
        }))
    }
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
        collections
            .iter()
            .any(|c| c.vid == VID && c.usage_page == USAGE_PAGE && c.usage == USAGE)
    }

    fn link(&self, _collections: &[HidCollection]) -> Link {
        Link::Receiver24G
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        // 没有应答 = 手柄已下线/休眠，返回 None 让上层把它从列表里移除
        let resp = GameSirNova::ask(probe, 1800)?;
        resp.into_reading()
    }

    /// `--raw`：把原始应答帧打印出来。
    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        GameSirNova::ask(probe, 1800).and_then(|r| r.raw)
    }
}
