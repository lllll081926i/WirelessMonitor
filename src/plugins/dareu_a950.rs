//! 达尔优 A950 无线鼠标（VID 0x260D）。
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

use std::time::{Duration, Instant};

use crate::hid::{self, HidCollection};
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};

const VID: u16 = 0x260D;
const PID_24G: u16 = 0x1074;
const PID_ALT: u16 = 0x1084;

const USAGE_PAGE_CMD: u16 = 0xFF02;
const USAGE_PAGE_RESP: u16 = 0xFF01;

const REPORT_ID: u8 = 0x08;
const REPORT_LEN: usize = 17;
const RESP_REPORT_ID: u8 = 0x09;
const CHECK_BASE: u8 = 0x55;

const CMD_CONNECT: u8 = 0x03;
const CMD_BATTERY: u8 = 0x04;

pub struct DareuA950;

impl DareuA950 {
    pub const ID: &'static str = "dareu-a950";

    fn cmd_channel<'a>(collections: &'a [HidCollection]) -> Option<&'a HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE_CMD)
            .or_else(|| collections.iter().find(|c| c.usage_page == USAGE_PAGE_RESP))
    }

    fn resp_channel<'a>(collections: &'a [HidCollection]) -> Option<&'a HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE_RESP)
            .or_else(|| collections.iter().find(|c| c.usage_page == USAGE_PAGE_CMD))
    }
}

fn checksum(frame: &[u8]) -> u8 {
    frame
        .iter()
        .take(16)
        .fold(CHECK_BASE, |acc, b| acc.wrapping_sub(*b))
}

fn build_frame(payload: &[u8]) -> [u8; REPORT_LEN] {
    let mut frame = [0u8; REPORT_LEN];
    frame[0] = REPORT_ID;
    let n = (REPORT_LEN - 2).min(payload.len());
    frame[1..1 + n].copy_from_slice(&payload[..n]);
    frame[16] = checksum(&frame);
    frame
}

/// 解析上行 input report，返回 15 字节 body（已校验）。
fn parse_response(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() >= REPORT_LEN && raw[0] == RESP_REPORT_ID {
        let frame = &raw[..REPORT_LEN];
        if checksum(frame) == frame[16] {
            return Some(frame[1..16].to_vec());
        }
        return None;
    }
    // 兜底：个别情况下平台剥掉了 report id（15 字节 body + 1 字节校验）
    if raw.len() >= 16 && checksum(&raw[..16]) == raw[15] && raw[0] != REPORT_ID {
        return Some(raw[..15].to_vec());
    }
    None
}

/// 下发一帧 payload 并等待应答 body，按 body[0] 匹配命令回显。
fn transact(
    tx: &hid::HidDev,
    rx: &hid::HidDev,
    payload: &[u8],
    timeout: Duration,
    retries: u32,
) -> Option<Vec<u8>> {
    let frame = build_frame(payload);
    let cmd = payload[0];
    for _ in 0..retries.max(1) {
        // 丢掉积压的旧应答，避免上一帧串到本次请求
        while rx.read(0).is_some() {}
        if !tx.set_feature(&frame) {
            std::thread::sleep(Duration::from_millis(20));
            continue;
        }
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            let remain = deadline.saturating_duration_since(Instant::now());
            let ms = remain.as_millis().max(1) as u32;
            match rx.read(ms) {
                Some(raw) => {
                    if let Some(body) = parse_response(&raw) {
                        if body[0] == cmd {
                            return Some(body);
                        }
                    }
                }
                None => std::thread::sleep(Duration::from_millis(3)),
            }
        }
    }
    None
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
        let vid_ok = collections.iter().any(|c| c.vid == VID);
        let pid_ok = collections
            .iter()
            .any(|c| c.vid == VID && (c.pid == PID_24G || c.pid == PID_ALT));
        vid_ok
            && pid_ok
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
        let cmd_coll = DareuA950::cmd_channel(probe.collections)?;
        let resp_coll = DareuA950::resp_channel(probe.collections)?;

        let tx = hid::HidDev::open_feature_only(cmd_coll)?;
        let rx = hid::HidDev::open(resp_coll)?;

        // 只发一次，不自动重试：休眠时重试也无用，读不到就交给
        // 「用户按一下鼠标就重读」的逻辑（见 input_watch.rs）。
        let body = transact(&tx, &rx, &[CMD_BATTERY], Duration::from_millis(350), 1)?;
        if body.len() < 7 || body[1] != 0 {
            return None;
        }
        let percent = body[5].min(100);
        let charging = body[6] != 0;

        // 命令 0x03 查在线位；只读，无副作用。休眠时鼠标只回缓存电量。
        let online = transact(&tx, &rx, &[CMD_CONNECT], Duration::from_millis(200), 1)
            .map(|b| b.len() > 5 && b[5] != 0);

        let mut reading = Reading::new(percent).charging(charging).online(online);
        if online == Some(false) {
            reading = reading.note("设备休眠，按一下鼠标键后自动重读");
        }
        Some(reading)
    }

    /// `--raw`：只发一条取电量命令，把 15 字节应答 body 打印出来。
    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        let cmd_coll = DareuA950::cmd_channel(probe.collections)?;
        let resp_coll = DareuA950::resp_channel(probe.collections)?;
        let tx = hid::HidDev::open_feature_only(cmd_coll)?;
        let rx = hid::HidDev::open(resp_coll)?;
        transact(&tx, &rx, &[CMD_BATTERY], Duration::from_millis(400), 2)
    }
}
