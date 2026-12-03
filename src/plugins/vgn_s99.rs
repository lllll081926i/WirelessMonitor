//! VGN S99 等「weisheng」家族无线键盘（VID 0x320F）。
//!
//! 协议来源：[`ex/vgn/docs/15_实测复盘_weisheng_踩坑与勘误.md`] 第 3、4、7 节，
//! 该结论来自真机实测（S99，2.4G `320F:5088` / 有线 `320F:5055`）。
//!
//! ```text
//! 通道      Output Report，report id 4，命令帧 7 字节，不补齐
//! 请求      04 | 00 00 1A 06 00 00 00            （GetBatterLevel = 26）
//! 应答      04 00 00 1A 06 00 00 00 4F 00 00 00
//!                         │  │  │  │  └── raw[8] = 电量 79
//!                         │  │  │  └───── raw[7] 恒为 0，不是电量
//!                         │  └──┴── raw[3] = 0x1A = 26，命令回显
//!                         └──────── raw[2] 恒为 0x00，不能当命令判据
//! ```
//!
//! **两个必须保留的实测结论：**
//! 1. 必须同时匹配 usage_page/usage（`0xFF1C/146`）：同一个接收器暴露 7 个集合，
//!    只按 VID/PID 开会拿到无法收发厂商命令的集合，`read` 直接报错。
//! 2. 休眠时全部命令回 `04 00 00 FF …`，与「配置被写坏」表现一致。
//!    协议层把 `d[4] == 0xFF` 判为休眠，绝不当成数据返回。

use crate::hid::HidCollection;
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};
use crate::probe::{self, Exchange};
use crate::proto::weisheng;

const VID: u16 = 0x320F;
const PID_DONGLE: u16 = 0x5088;
const PID_WIRED: u16 = 0x5055;

/// 只有这个集合能收发厂商命令。
const USAGE_PAGE: u16 = 0xFF1C;
const USAGE: u16 = 146;

pub struct VgnS99;

impl VgnS99 {
    pub const ID: &'static str = "vgn-weisheng";

    /// 挑出能收发的集合：有线通道优先，避免无线丢包。
    fn channel(collections: &[HidCollection]) -> Option<&HidCollection> {
        collections
            .iter()
            .filter(|c| c.usage_page == USAGE_PAGE && c.usage == USAGE)
            .min_by_key(|c| if c.pid == PID_WIRED { 0 } else { 1 })
    }

    fn ask(probe: &Probe<'_>, timeout_ms: u64, rounds: u32) -> Option<probe::Response> {
        let coll = VgnS99::channel(probe.collections)?;
        let mut ex = Exchange::output(coll, timeout_ms);
        ex.rounds = rounds;
        Some(probe::transact(&ex, || weisheng::build().to_vec(), |raw| {
            weisheng::parse(raw)
        }))
    }
}

impl BatteryPlugin for VgnS99 {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn display_name(&self) -> &'static str {
        "VGN S99 无线键盘"
    }

    fn kind(&self) -> Kind {
        Kind::Keyboard
    }

    fn matches(&self, collections: &[HidCollection]) -> bool {
        collections.iter().any(|c| {
            c.vid == VID
                && (c.pid == PID_DONGLE || c.pid == PID_WIRED)
                && c.usage_page == USAGE_PAGE
                && c.usage == USAGE
        })
    }

    fn link(&self, collections: &[HidCollection]) -> Link {
        // 有线通道最可靠：优先 0x5055（本体），其次 0x5088（dongle）
        if collections.iter().any(|c| c.vid == VID && c.pid == PID_WIRED) {
            Link::Wired
        } else {
            Link::Receiver24G
        }
    }

    /// 这个家族的电量帧**没有充电位字段**（docs/04、docs/15 均明确记录，
    /// `raw[9]` 恒为 0），所以只能按连接方式判断：
    /// 插着 USB-C 数据线（有线通道 320F:5055）时就是在充电。
    fn charging(&self, collections: &[HidCollection]) -> Option<bool> {
        let wired = collections.iter().any(|c| c.vid == VID && c.pid == PID_WIRED);
        let dongle = collections.iter().any(|c| c.vid == VID && c.pid == PID_DONGLE);
        if wired {
            Some(true)
        } else if dongle {
            Some(false)
        } else {
            None
        }
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        // 只发一次，不自动重试：读不到就交给「用户一动就重读」的逻辑
        // （见 input_watch.rs）—— 自动重试既唤不醒休眠设备，也拖慢轮询。
        let resp = VgnS99::ask(probe, 500, 1)?;
        match resp.outcome {
            probe::Outcome::Data(r) => {
                // 设备在线但没给百分比的边界情况：保留在线位
                Some(r.online(Some(true)))
            }
            probe::Outcome::Asleep => Some(
                Reading::default()
                    .online(Some(false))
                    .note("键盘休眠中，按任意键后自动重读"),
            ),
            // 写失败 / 超时：键盘可能刚休眠，标记离线以便触发输入唤醒
            probe::Outcome::Unavailable | probe::Outcome::Silence => {
                Some(Reading::default().online(Some(false)))
            }
        }
    }

    /// `--raw`：只发一条取电量命令，把原始应答帧打印出来。
    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        VgnS99::ask(probe, 600, 2).and_then(|r| r.raw)
    }
}
