//! 达尔优 A950 / A955 无线鼠标（VID 0x260D）。
//!
//! 协议来源：[`ex/dareu_a950_re/docs/protocol.md`]，并在真机只读验证过
//! （[`ex/dareu_a950_re/evidence/readonly-probe.log`]）。
//!
//! ```text
//! 下行命令   usage_page 0xFF02, usage 2, 17 字节 Feature Report, report id 0x08
//! 上行应答   usage_page 0xFF01, usage 0, 17 字节 Input   Report, report id 0x09
//! 校验       chk = (0x55 - sum(frame[0..15])) & 0xFF   （两个方向同式）
//!
//! 命令 0x03  连接状态：body[5] = 设备在线位（休眠时为 0）
//! 命令 0x04  电量：    body[5] = 电量 0..100，body[6] = 充电标志
//! ```
//!
//! 实测应答：`09 04 00 00 00 02 64 00 00 … E2` → 电量 0x64 = 100%，未充电。
//!
//! 帧的拼装与解析在 [`crate::proto::compx17`]（纯函数，可离线回放）；
//! 本文件只负责「认领哪几个集合」与「走哪条通道」。

use crate::hid::HidCollection;
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};
use crate::probe::{self, Exchange, Outcome, Response};
use crate::proto::{compx17, CompxBattery, Reply};

const VID: u16 = 0x260D;
const PID_24G: u16 = 0x1074;
const PID_ALT: u16 = 0x1084;

const USAGE_PAGE_CMD: u16 = 0xFF02;
const USAGE_PAGE_RESP: u16 = 0xFF01;

const REPORT_ID: u8 = 0x08;
const RESP_REPORT_ID: u8 = 0x09;

pub struct DareuA950;

impl DareuA950 {
    pub const ID: &'static str = "dareu-a950";

    fn cmd_channel(collections: &[HidCollection]) -> Option<&HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE_CMD)
            .or_else(|| collections.iter().find(|c| c.usage_page == USAGE_PAGE_RESP))
    }

    fn resp_channel(collections: &[HidCollection]) -> Option<&HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE_RESP)
            .or_else(|| collections.iter().find(|c| c.usage_page == USAGE_PAGE_CMD))
    }

    /// 下发一条命令。`on_body` 拿到剥壳校验后的 15 字节 body。
    fn ask(probe: &Probe<'_>, cmd: u8, timeout_ms: u64, rounds: u32) -> Option<Response> {
        let tx = DareuA950::cmd_channel(probe.collections)?;
        let rx = DareuA950::resp_channel(probe.collections)?;

        let mut ex = Exchange::feature_then_input(tx, rx, timeout_ms);
        ex.rounds = rounds;

        Some(probe::transact(
            &ex,
            || compx17::build(REPORT_ID, &[cmd]).to_vec(),
            |raw| match compx17::parse_frame(raw, RESP_REPORT_ID) {
                // 剥壳成功但命令回显不匹配：不是本次请求的应答
                Some(body) if body.first() != Some(&cmd) => Reply::Foreign,
                Some(body) => parse_body(cmd, &body),
                // 校验失败 / 长度不够：噪声帧
                None => Reply::Foreign,
            },
        ))
    }
}

/// 把 body 分派给对应的解析器。
///
/// 在线位不是电量，用 `Reading::online` 承载，`percent` 保持 `None`，
/// 这样上层能把「读到了设备但不知道电量」和「读到实时电量」分开。
fn parse_body(cmd: u8, body: &[u8]) -> Reply {
    match cmd {
        // 达尔优 A950 实测 `body[5]` 直接是百分比（80 = 0x50，100 = 0x64）
        compx17::CMD_BATTERY => compx17::parse_battery(body, CompxBattery::Percent),
        compx17::CMD_CONNECT => match compx17::parse_online(body) {
            Some(online) => Reply::Data(Reading::default().online(Some(online))),
            None => Reply::Foreign,
        },
        _ => Reply::Foreign,
    }
}

impl BatteryPlugin for DareuA950 {
    fn id(&self) -> &'static str {
        Self::ID
    }

    fn display_name(&self) -> &'static str {
        "达尔优 A950 无线鼠标"
    }

    fn kind(&self) -> Kind {
        Kind::Mouse
    }

    fn matches(&self, collections: &[HidCollection]) -> bool {
        collections
            .iter()
            .any(|c| c.vid == VID && (c.pid == PID_24G || c.pid == PID_ALT))
            && collections.iter().any(|c| c.usage_page == USAGE_PAGE_CMD)
            && collections.iter().any(|c| c.usage_page == USAGE_PAGE_RESP)
    }

    fn link(&self, collections: &[HidCollection]) -> Link {
        if collections.iter().any(|c| c.pid == PID_24G) {
            Link::Receiver24G
        } else {
            Link::Wired
        }
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        // 只发一次，不自动重试：休眠时重试也无用，读不到就交给
        // 「用户按一下鼠标就重读」的逻辑（见 input_watch.rs）。
        let battery = DareuA950::ask(probe, compx17::CMD_BATTERY, 350, 1)?;
        let mut reading = match battery.outcome {
            Outcome::Data(r) => r,
            Outcome::Asleep => return Some(Reading::default().online(Some(false))),
            _ => return None,
        };

        // 命令 0x03 查在线位；只读，无副作用。休眠时鼠标只回缓存电量。
        let online = DareuA950::ask(probe, compx17::CMD_CONNECT, 200, 1)
            .and_then(|r| match r.outcome {
                Outcome::Data(d) => d.online,
                Outcome::Asleep => Some(false),
                _ => None,
            });

        if online == Some(false) {
            reading = reading
                .online(Some(false))
                .note("设备休眠，按一下鼠标键后自动重读");
        } else {
            reading = reading.online(online);
        }
        Some(reading)
    }

    /// `--raw`：只发一条取电量命令，把原始应答帧打印出来。
    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        DareuA950::ask(probe, compx17::CMD_BATTERY, 400, 2).and_then(|r| r.raw)
    }
}
