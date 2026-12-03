//! 插件模板：复制这个文件来加一台新设备。
//!
//! # 步骤
//!
//! 1. 复制为 `src/plugins/<你的设备>.rs`，把 `Template` 换成你的名字；
//! 2. 填 `VID` / `PID` / usage 与帧常量；
//! 3. 实现 `matches` 与 `poll`（`link` / `charging` / `debug_raw` 按需覆盖）；
//! 4. 在 `src/plugins/mod.rs` 的 `all()` 里加一行。
//!
//! 协议复杂到需要单独回放测试时，把帧的拼装与解析搬进
//! [`crate::proto`]（那边是纯函数，可以直接拿真机报文做单元测试），
//! 本文件只留"用哪个集合、走哪条通道"。
//!
//! # 为什么这个文件也在 `mod.rs` 里注册
//!
//! 它曾经不注册，结果 `Reading::unread` 这类 API 改了之后模板静默腐烂，
//! 谁照抄谁编译失败。现在它在 `mod.rs` 里以 `#[allow(dead_code)]` 注册，
//! **每次 `cargo build` 都会被编译检查**，但不在 `all()` 里，所以永远不会运行。

#![allow(dead_code)]

use crate::hid::HidCollection;
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};
use crate::probe::{self, Exchange, Outcome, Response};
use crate::proto::Reply;

// ---------------------------------------------------------------------------
// 1. 设备身份
// ---------------------------------------------------------------------------

const VID: u16 = 0x0000;
const PID_24G: u16 = 0x0000;
const PID_WIRED: u16 = 0x0000;

/// 能收发厂商命令的那个 HID 集合。
///
/// 同一个接收器通常暴露 5~8 个集合，**必须按 usage_page + usage 精确匹配** ——
/// 只按 VID/PID 开会拿到无法收发厂商命令的集合，读写直接报错。
const USAGE_PAGE: u16 = 0xFF00;
const USAGE: u16 = 0x0001;

const REPORT_ID: u8 = 0x00;
const REPORT_LEN: usize = 8;
/// 查询电量的命令字节。
const CMD_BATTERY: u8 = 0x00;
/// 应答里命令回显的下标（**先用真实报文确认再填**）。
const ECHO_INDEX: usize = 1;
/// 应答里电量的下标。
const PERCENT_INDEX: usize = 7;

pub struct Template;

impl Template {
    /// 挑出能收发命令的那个集合。
    ///
    /// `collections` 只包含同一 VID/PID 下的集合，所以这里只需要比 usage。
    fn channel(collections: &[HidCollection]) -> Option<&HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE && c.usage == USAGE)
    }

    /// 组装一次交互。
    ///
    /// 三种传输方式按设备实际行为选一种：
    ///
    /// | 设备行为 | 构造函数 |
    /// |---|---|
    /// | Output Report 下发 + Input Report 收 | `Exchange::output` |
    /// | Feature 下发 + Input 收（读写分离集合） | `Exchange::feature_then_input` |
    fn exchange<'a>(coll: &'a HidCollection, timeout_ms: u64) -> Exchange<'a> {
        Exchange::output(coll, timeout_ms)
    }

    fn ask(probe: &Probe<'_>, timeout_ms: u64, rounds: u32) -> Option<Response> {
        let coll = Template::channel(probe.collections)?;
        let mut ex = Template::exchange(coll, timeout_ms);
        ex.rounds = rounds;

        Some(probe::transact(
            &ex,
            || Template::build().to_vec(),
            Template::parse,
        ))
    }

    /// 构造请求帧。
    fn build() -> [u8; REPORT_LEN] {
        let mut frame = [0u8; REPORT_LEN];
        frame[0] = REPORT_ID;
        frame[1] = CMD_BATTERY;
        frame
    }

    /// 解析应答。
    ///
    /// **必须只认自己的应答帧**：很多设备的输入端点空闲时会持续推噪声帧
    /// （实测有的每秒 290 帧），只比对 report id 会把垃圾当电量。
    ///
    /// 返回 [`Reply`] 而不是 `Option<u8>`，因为"读不到"有三种不同含义：
    /// 休眠、忙、外来帧，三者的后续处理完全不同。
    fn parse(raw: &[u8]) -> Reply {
        // 剥不剥 report id 取决于设备：`report id = 0x00` 在 HID 里表示
        // 「没有 report id 前缀」，此时写好剥一位会把真实数据错位。
        // 所以只在 REPORT_ID 非 0 时才尝试剥壳。
        let d = if REPORT_ID != 0 && raw.first() == Some(&REPORT_ID) {
            &raw[1..]
        } else {
            raw
        };
        if d.len() <= PERCENT_INDEX {
            return Reply::Foreign;
        }
        // 命令回显不对 → 不是本次请求的应答
        if d[ECHO_INDEX] != CMD_BATTERY {
            return Reply::Foreign;
        }
        // 设备用某个固定值表示"我现在休眠"，**查真机报文确认这个值**。
        // 不判这一条会把休眠码当成电量显示出来。
        if ECHO_INDEX + 1 < d.len() && d[ECHO_INDEX + 1] == 0xFF {
            return Reply::Asleep;
        }
        Reply::Data(Reading::new(d[PERCENT_INDEX]))
    }
}

// ---------------------------------------------------------------------------
// 2. 插件实现
// ---------------------------------------------------------------------------

impl BatteryPlugin for Template {
    fn id(&self) -> &'static str {
        "vendor-model"
    }

    fn display_name(&self) -> &'static str {
        "厂商 型号"
    }

    fn kind(&self) -> Kind {
        Kind::Mouse
    }

    fn matches(&self, collections: &[HidCollection]) -> bool {
        collections.iter().any(|c| {
            c.vid == VID
                && (c.pid == PID_24G || c.pid == PID_WIRED)
                && c.usage_page == USAGE_PAGE
                && c.usage == USAGE
        })
    }

    fn link(&self, collections: &[HidCollection]) -> Link {
        if collections.iter().any(|c| c.pid == PID_WIRED) {
            Link::Wired
        } else {
            Link::Receiver24G
        }
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        // 只发一次，不自动重试：休眠时重试既唤不醒设备又拖慢轮询。
        // 读不到就交给「用户一动就重读」（见 input_watch.rs）。
        let resp = Template::ask(probe, 500, 1)?;
        match resp.outcome {
            Outcome::Data(r) => Some(r.online(Some(true))),
            // 休眠：保留上次电量，界面标"休眠"
            Outcome::Asleep => Some(
                Reading::default()
                    .online(Some(false))
                    .note("设备休眠，按一下键后自动重读"),
            ),
            // 超时 / 通道打不开：手柄这类设备应当返回 None（上层会撤掉图标）
            Outcome::Silence | Outcome::Unavailable => None,
        }
    }

    /// 协议里没有充电位时才需要实现这个。
    ///
    /// 例如键盘可以按"有线通道 / 无线通道"推断，读不到就返回 None。
    fn charging(&self, _collections: &[HidCollection]) -> Option<bool> {
        None
    }

    /// 排错用：返回一条原始应答，供 `WirelessMonitor.exe --raw` 打印。
    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        Template::ask(probe, 600, 2).and_then(|r| r.raw)
    }
}

// ---------------------------------------------------------------------------
// 3. 自检：模板本身必须永远能跑通
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// 请求帧的布局是硬约束，改错了真机上会直接写失败。
    #[test]
    fn request_frame_layout() {
        let f = Template::build();
        assert_eq!(f.len(), REPORT_LEN);
        assert_eq!(f[0], REPORT_ID);
        assert_eq!(f[1], CMD_BATTERY);
    }

    /// 噪声帧必须被拒，不能当电量。
    #[test]
    fn rejects_foreign_frame() {
        let mut raw = [0u8; 16];
        raw[ECHO_INDEX] = 0x7E; // 不是 CMD_BATTERY
        assert_eq!(Template::parse(&raw), Reply::Foreign);
    }

    /// 正常应答能读出电量。
    #[test]
    fn reads_percent() {
        let mut raw = [0u8; 16];
        raw[ECHO_INDEX] = CMD_BATTERY;
        raw[PERCENT_INDEX] = 64;
        match Template::parse(&raw) {
            Reply::Data(r) => assert_eq!(r.percent, Some(64)),
            other => panic!("应当读出 64%，实际 {other:?}"),
        }
    }

    /// 休眠码不能被当成电量。
    #[test]
    fn sleep_code_is_not_percent() {
        let mut raw = [0u8; 16];
        raw[ECHO_INDEX] = CMD_BATTERY;
        raw[ECHO_INDEX + 1] = 0xFF;
        assert_eq!(Template::parse(&raw), Reply::Asleep);
    }

    /// report id 为 0 时不剥壳（HID 用 0 表示“无前缀”）。
    /// 这条用例盯的是一个真实踩过的坑：写好剥一位会让所有下标错位。
    #[test]
    fn zero_report_id_does_not_shift() {
        assert_eq!(REPORT_ID, 0, "本用例前提是模板的 REPORT_ID 为 0");
        let mut raw = [0u8; 16];
        raw[ECHO_INDEX] = CMD_BATTERY;
        raw[PERCENT_INDEX] = 42;
        match Template::parse(&raw) {
            Reply::Data(r) => assert_eq!(r.percent, Some(42)),
            other => panic!("不应当剥壳，实际 {other:?}"),
        }
    }
}
