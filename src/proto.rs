//! 纯协议层：只做**帧构造**与**应答解析**，不含任何 Win32 调用。
//!
//! # 为什么要单独拆出来
//!
//! 原先各设备的帧格式与解析都埋在各自的 `poll()` 里，`poll()` 一开句柄就没法测。
//! 拆开之后：
//!
//! * 解析逻辑可以拿真机抓到的报文直接回放验证；
//! * 交互流程（打开通道、下发、等应答、丢弃噪声帧）收敛到
//!   [`crate::probe`] 的通用运行器，加设备只写"怎么拼帧、怎么读字节"；
//! * 同一类帧格式可以被多个型号复用。
//!
//! # 三态应答
//!
//! 解析结果不是 `Option<电量>`，而是 [`Reply`]：
//!
//! * [`Reply::Data`] —— 读到了有效电量；
//! * [`Reply::Asleep`] —— 设备明确回了"我现在休眠"（不是本帧的应答，不能当数据）；
//! * [`Reply::Foreign`] —— 不是本协议的应答，继续等下一帧。
//!
//! 休眠必须与噪音分开：把休眠帧当成电量会显示 0% 或 255%，
//! 而把它当成噪音则会一直等到超时、白白拖慢轮询。

use crate::plugin::Reading;

/// 一次应答解析的结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// 有效电量读数。
    Data(Reading),
    /// 设备在线但休眠，本帧不含电量。
    Asleep,
    /// 不是本协议的应答（噪声帧 / 别的设备串进来的）。
    Foreign,
}

impl Reply {
    /// 能否转成对外读数。
    pub fn into_reading(self) -> Option<Reading> {
        match self {
            Reply::Data(r) => Some(r),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Compx 17 字节（达尔优 / Scyrox / Pulsar / AJAZZ / 红龙 …）
// ---------------------------------------------------------------------------

/// Compx 平台的电量编码。同一平台有两种固件，必须按型号区分。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CompxBattery {
    /// 原始值直接是百分比（0..100）。达尔优 A950 实测如此。
    Percent,
    /// 原始值是 0..10 的档位，需乘 10。红龙 M801P 等按公开记录如此。
    Steps,
}

/// Compx 17 字节帧：`[report_id, cmd, status, ..., len, level, ext_power, ..., checksum]`。
///
/// 校验式（两个方向同式）：`chk = (0x55 - sum(frame[0..15])) & 0xFF`。
///
/// # 字段布局（剥壳后的 body 下标）
///
/// ```text
/// body[0]  cmd
/// body[1]  status（0 = 成功）
/// body[4]  len
/// body[5]  电量原始值（编码见 [`CompxBattery`]）
/// body[6]  外部供电标志
/// ```
///
/// 达尔优真机报文：`body = 04 00 00 00 02 64 00 …` → `body[5] = 0x64 = 100%`。
pub mod compx17 {
    use super::{CompxBattery, Reply};
    use crate::plugin::Reading;

    pub const REPORT_LEN: usize = 17;
    pub const CHECK_BASE: u8 = 0x55;
    /// 电量命令。
    pub const CMD_BATTERY: u8 = 0x04;
    /// 连接状态命令。
    pub const CMD_CONNECT: u8 = 0x03;
    /// 应答里 `body[1]` 为 0 表示命令成功。
    pub const STATUS_OK: u8 = 0x00;
    /// 档位编码下的最大档。
    pub const BATTERY_MAX_LEVEL: u8 = 10;

    /// 校验：`0x55` 减去前 16 字节之和。
    pub fn checksum(frame: &[u8]) -> u8 {
        frame
            .iter()
            .take(REPORT_LEN - 1)
            .fold(CHECK_BASE, |acc, b| acc.wrapping_sub(*b))
    }

    /// 构造一帧：`report_id` + 命令 + 补零 + 校验。
    pub fn build(report_id: u8, payload: &[u8]) -> [u8; REPORT_LEN] {
        let mut frame = [0u8; REPORT_LEN];
        frame[0] = report_id;
        let n = (REPORT_LEN - 2).min(payload.len());
        frame[1..1 + n].copy_from_slice(&payload[..n]);
        frame[REPORT_LEN - 1] = checksum(&frame);
        frame
    }

    /// 校验并剥掉包头包尾，返回 15 字节 body。
    ///
    /// 平台有时会剥掉 report id（此时整帧只有 16 字节），两种都接受。
    pub fn parse_frame(raw: &[u8], report_id: u8) -> Option<Vec<u8>> {
        if raw.len() >= REPORT_LEN && raw[0] == report_id {
            let frame = &raw[..REPORT_LEN];
            if checksum(frame) == frame[REPORT_LEN - 1] {
                return Some(frame[1..REPORT_LEN - 1].to_vec());
            }
            return None;
        }
        if raw.len() >= 16 && raw[0] != report_id && checksum(&raw[..16]) == raw[15] {
            return Some(raw[..15].to_vec());
        }
        None
    }

    /// 解析电量应答。
    pub fn parse_battery(body: &[u8], encoding: CompxBattery) -> Reply {
        if body.len() < 7 || body[0] != CMD_BATTERY {
            return Reply::Foreign;
        }
        if body[1] != STATUS_OK {
            // 状态位非 0：命令被拒（多半是休眠），不是电量
            return Reply::Asleep;
        }
        let raw = body[5];
        let percent = match encoding {
            CompxBattery::Percent => {
                if raw > 100 {
                    return Reply::Foreign;
                }
                raw
            }
            CompxBattery::Steps => {
                if raw > BATTERY_MAX_LEVEL {
                    return Reply::Foreign;
                }
                (raw as u16 * 100 / BATTERY_MAX_LEVEL as u16) as u8
            }
        };
        let charging = body[6] != 0;
        Reply::Data(Reading::new(percent).charging(charging))
    }

    /// 解析连接状态应答：`body[5] != 0` 表示设备在线。
    pub fn parse_online(body: &[u8]) -> Option<bool> {
        if body.len() > 5 && body[0] == CMD_CONNECT {
            Some(body[5] != 0)
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// Sinowealth 65 字节（Glorious / WLmouse / G-Wolves / LAMZU / 雷神）
// ---------------------------------------------------------------------------

/// Sinowealth 65 字节 Feature 帧。
///
/// ```text
/// 请求  00 00 00 02 02 <page> <cmd> 00 … 00        共 65 字节
/// 应答  … <awake> … 02 00 83 <charging> <pct> …
/// ```
///
/// 多个开源实现的记录一致：请求 `00 00 02 02 00 83`，
/// 响应签名 `02 00 83` 之后的第 1 字节是充电位、第 2 字节是电量。
/// 签名前若干字节的 `A1`/`A2` 表示唤醒、`A4` 表示休眠。
pub mod sinowealth {
    use super::Reply;
    use crate::plugin::Reading;

    pub const REPORT_LEN: usize = 65;
    /// 电量命令。
    pub const CMD_BATTERY: u8 = 0x83;
    /// 帧内响应签名：`02 00 83`。
    pub const SIG_02: u8 = 0x02;
    pub const SIG_00: u8 = 0x00;
    /// 唤醒态标志。
    pub const AWAKE_A1: u8 = 0xA1;
    pub const AWAKE_A2: u8 = 0xA2;
    /// 休眠态标志。
    pub const ASLEEP_A4: u8 = 0xA4;

    /// 构造请求帧。
    pub fn build(page: u8, cmd: u8) -> [u8; REPORT_LEN] {
        let mut f = [0u8; REPORT_LEN];
        f[3] = 0x02;
        f[4] = 0x02;
        f[5] = page;
        f[6] = cmd;
        f
    }

    /// 解析应答。
    ///
    /// **必须先定位签名再取值**：帧内其他位置也有 `0x83`，
    /// 直接按下标取会把协议头当成电量。
    pub fn parse(raw: &[u8]) -> Reply {
        if raw.len() < 8 {
            return Reply::Foreign;
        }
        for i in 5..raw.len().saturating_sub(2) {
            if raw[i] == CMD_BATTERY && raw[i - 1] == SIG_00 && raw[i - 2] == SIG_02 {
                // 签名前第 5 字节是唤醒态标志
                match raw[i - 5] {
                    AWAKE_A1 | AWAKE_A2 => {}
                    ASLEEP_A4 => return Reply::Asleep,
                    _ => {}
                }
                let charging = raw[i + 1] != 0;
                let pct = raw[i + 2];
                if pct > 100 {
                    return Reply::Foreign;
                }
                return Reply::Data(Reading::new(pct).charging(charging));
            }
        }
        Reply::Foreign
    }
}

// ---------------------------------------------------------------------------
// Nordic 64 字节（达摩鲨 / 仁魔 / CHAOS / 唯硕）
// ---------------------------------------------------------------------------

/// Nordic 64 字节 Output 帧，校验 `sum(0..63) + chk == 0xA1`。
///
/// ```text
/// 请求  41|01 00 81 01 00 … <chk>      共 64 字节
/// 应答  01|41 … 01 … <pct>             电量位置因固件版本而异
/// ```
pub mod nordic64 {
    use super::Reply;
    use crate::plugin::Reading;

    pub const REPORT_LEN: usize = 64;
    pub const CHECK_BASE: u8 = 0xA1;
    /// 无线报告号。
    pub const RID_WIRELESS: u8 = 0x41;
    /// 有线报告号。
    pub const RID_WIRED: u8 = 0x01;
    pub const OP_BASE_INFO: u8 = 0x81;
    pub const SUB_POWER: u8 = 0x01;

    /// 校验：`0xA1` 减去前 63 字节之和。
    pub fn checksum(frame: &[u8]) -> u8 {
        frame
            .iter()
            .take(REPORT_LEN - 1)
            .fold(CHECK_BASE, |acc, b| acc.wrapping_sub(*b))
    }

    /// 构造请求帧。
    pub fn build(wireless: bool) -> [u8; REPORT_LEN] {
        let mut f = [0u8; REPORT_LEN];
        f[0] = if wireless { RID_WIRELESS } else { RID_WIRED };
        f[2] = OP_BASE_INFO;
        f[3] = SUB_POWER;
        f[REPORT_LEN - 1] = checksum(&f);
        f
    }

    /// 解析应答。
    ///
    /// 电量位置因固件版本不同：老版在 `d[6]`，新版在 `d[11]`。
    /// 区分依据是几个已知的新版模具标识，以及
    /// "`d[6]` 超出 0..100 而 `d[11]` 在范围内"。
    pub fn parse(raw: &[u8]) -> Reply {
        if raw.len() < 12 {
            return Reply::Foreign;
        }
        // 有些平台会在前面多一个 0x00，剥掉再定位
        let d =
            if raw.len() >= 13 && raw[0] == 0x00 && (raw[1] & 0x3F) == 0x01 && raw[4] == 0x01 {
                &raw[1..]
            } else {
                raw
            };
        if d.len() < 12 || (d[0] & 0x3F) != 0x01 || d[3] != SUB_POWER {
            return Reply::Foreign;
        }

        // 已知的新版模具标识（d[6]/d[7] 为这对值即走 d[11]）
        const V2_TAGS: [(u8, u8); 5] = [
            (0x15, 0x19),
            (0x2D, 0x36),
            (0xDA, 0x0B),
            (0x8A, 0x24),
            (0x34, 0x34),
        ];
        let is_v2 = V2_TAGS.contains(&(d[6], d[7]))
            || d[6] > 100
            || (d[6] == 0 && d[10] <= 3 && (1..=100).contains(&d[11]));
        let pct = if is_v2 { d[11] } else { d[6] };
        if pct > 100 {
            return Reply::Foreign;
        }
        let charging = if is_v2 { d[10] & 0x03 != 0 } else { d[7] != 0 };
        Reply::Data(Reading::new(pct).charging(charging))
    }
}

// ---------------------------------------------------------------------------
// VGN S99 / weisheng 家族键盘
// ---------------------------------------------------------------------------

/// weisheng 家族：Output Report，report id 4，命令帧 7 字节不补齐。
pub mod weisheng {
    use super::Reply;
    use crate::plugin::Reading;

    pub const REPORT_ID: u8 = 4;
    pub const CMD_GET_BATTERY: u8 = 26;
    /// 固件/dongle 的「命令失败」码：休眠时所有命令都回这个。
    pub const STATUS_FAIL: u8 = 0xFF;

    /// 构造请求帧。
    pub fn build() -> [u8; 8] {
        [REPORT_ID, 0, 0, CMD_GET_BATTERY, 6, 0, 0, 0]
    }

    /// 解析应答。
    ///
    /// 剥壳后（`d` = 去掉 report id 的部分）的实测布局：
    ///
    /// ```text
    /// d[2] = 0x1A = 26  命令回显（必须先看这个）
    /// d[3] = 0x06       固定字段
    /// d[7] = 0x4F = 79  电量
    /// ```
    ///
    /// **`d[1]` 恒为 0x00，不能当命令判据**。
    ///
    /// 休眠时固件把命令回显位写成 0xFF（`04 00 00 FF …`），
    /// 与"配置被写坏"同形，必须判为休眠。
    pub fn parse(raw: &[u8]) -> Reply {
        if raw.is_empty() {
            return Reply::Foreign;
        }
        let d = if raw[0] == REPORT_ID { &raw[1..] } else { raw };
        if d.len() <= 7 {
            return Reply::Foreign;
        }
        if d[2] == STATUS_FAIL || d[3] == STATUS_FAIL {
            return Reply::Asleep;
        }
        if d[2] != CMD_GET_BATTERY {
            return Reply::Foreign;
        }
        Reply::Data(Reading::new(d[7]))
    }
}

// ---------------------------------------------------------------------------
// GameSir 超新星 / Super Nova
// ---------------------------------------------------------------------------

/// GameSir 手柄：Output Report id 7，帧头 `[len][cmd][sub]`，无校验。
pub mod gamesir {
    use super::Reply;
    use crate::plugin::Reading;

    pub const REPORT_ID_OUT: u8 = 0x07;
    pub const REPORT_ID_IN: u8 = 0x06;
    pub const REPORT_LEN: usize = 32;
    pub const CMD_DEVICE_INFO: u8 = 0x0A;
    pub const SUB_BUILTIN: u8 = 0x01;
    /// 固件用 255 表示"充电中、不回百分比"。
    pub const CHARGING_SENTINEL: u8 = 255;

    /// 构造请求帧：`07 03 0A 01` + 28 字节零。
    pub fn build() -> [u8; REPORT_LEN] {
        let mut buf = [0u8; REPORT_LEN];
        buf[0] = REPORT_ID_OUT;
        buf[1] = 3;
        buf[2] = CMD_DEVICE_INFO;
        buf[3] = SUB_BUILTIN;
        buf
    }

    /// 解析应答。必须 report id + cmd + sub 三条一起筛。
    pub fn parse(raw: &[u8]) -> Reply {
        if raw.len() < 14 {
            return Reply::Foreign;
        }
        if raw[0] != REPORT_ID_IN || raw[2] != CMD_DEVICE_INFO || raw[3] != SUB_BUILTIN {
            return Reply::Foreign;
        }
        match raw[13] {
            CHARGING_SENTINEL => Reply::Data(
                Reading::new(100)
                    .charging(true)
                    .note("充电中（固件不回百分比）"),
            ),
            v => Reply::Data(Reading::new(v.min(100))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Compx 17B（达尔优 A950）---------------------------------------

    #[test]
    fn compx_checksum_matches_all_zero_body() {
        let f = compx17::build(0x08, &[]);
        assert_eq!(f[16], 0x4D);
        assert_eq!(compx17::checksum(&f), f[16]);
    }

    #[test]
    fn compx_roundtrip_rejects_corrupted_frame() {
        let mut f = compx17::build(0x09, &[compx17::CMD_BATTERY]);
        assert!(compx17::parse_frame(&f, 0x09).is_some());
        f[5] ^= 0xFF;
        assert!(compx17::parse_frame(&f, 0x09).is_none());
        let mut g = compx17::build(0x09, &[compx17::CMD_BATTERY]);
        g[16] ^= 0x01;
        assert!(compx17::parse_frame(&g, 0x09).is_none());
    }

    /// 达尔优真机报文 `body = 04 00 00 00 02 64 00 …` → `body[5]=0x64` 直接是 100%。
    #[test]
    fn compx_dareu_reports_percent_directly() {
        let mut frame = [0u8; compx17::REPORT_LEN];
        frame[0] = 0x09;
        frame[1] = compx17::CMD_BATTERY;
        frame[6] = 0x64;
        frame[16] = compx17::checksum(&frame);
        let body = compx17::parse_frame(&frame, 0x09).expect("校验应当通过");
        match compx17::parse_battery(&body, CompxBattery::Percent) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(100));
                assert!(!r.charging);
            }
            other => panic!("应当读出 100%，实际 {other:?}"),
        }
    }

    /// 80% 是实测读到过的值，不能因为编码判断失误而变成 8%。
    #[test]
    fn compx_eighty_percent_stays_eighty() {
        let mut frame = [0u8; compx17::REPORT_LEN];
        frame[0] = 0x09;
        frame[1] = compx17::CMD_BATTERY;
        frame[6] = 80;
        frame[16] = compx17::checksum(&frame);
        let body = compx17::parse_frame(&frame, 0x09).unwrap();
        match compx17::parse_battery(&body, CompxBattery::Percent) {
            Reply::Data(r) => assert_eq!(r.percent, Some(80)),
            other => panic!("应当读出 80%，实际 {other:?}"),
        }
    }

    /// 档位编码的固件：原始值 8 应当换算成 80%。
    #[test]
    fn compx_steps_encoding_scales_by_ten() {
        let mut frame = [0u8; compx17::REPORT_LEN];
        frame[0] = 0x09;
        frame[1] = compx17::CMD_BATTERY;
        frame[6] = 8;
        frame[16] = compx17::checksum(&frame);
        let body = compx17::parse_frame(&frame, 0x09).unwrap();
        match compx17::parse_battery(&body, CompxBattery::Steps) {
            Reply::Data(r) => assert_eq!(r.percent, Some(80), "8 档应换算成 80%"),
            other => panic!("应当换算成 80%，实际 {other:?}"),
        }
    }

    #[test]
    fn compx_rejects_out_of_range() {
        // 百分比编码下 200 非法
        let mut body = [0u8; 15];
        body[0] = compx17::CMD_BATTERY;
        body[5] = 200;
        assert_eq!(
            compx17::parse_battery(&body, CompxBattery::Percent),
            Reply::Foreign
        );
        // 档位编码下 11 非法
        let mut b2 = [0u8; 15];
        b2[0] = compx17::CMD_BATTERY;
        b2[5] = 11;
        assert_eq!(
            compx17::parse_battery(&b2, CompxBattery::Steps),
            Reply::Foreign
        );
    }

    #[test]
    fn compx_nonzero_status_is_asleep_not_data() {
        let body = [0x04, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            compx17::parse_battery(&body, CompxBattery::Percent),
            Reply::Asleep
        );
    }

    #[test]
    fn compx_external_power_bit() {
        let mut frame = [0u8; compx17::REPORT_LEN];
        frame[0] = 0x09;
        frame[1] = compx17::CMD_BATTERY;
        frame[6] = 50;
        frame[7] = 1;
        frame[16] = compx17::checksum(&frame);
        let body = compx17::parse_frame(&frame, 0x09).unwrap();
        match compx17::parse_battery(&body, CompxBattery::Percent) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(50));
                assert!(r.charging);
            }
            other => panic!("应当识别充电中，实际 {other:?}"),
        }
    }

    #[test]
    fn compx_online_flag() {
        let mut body = [0u8; 15];
        body[0] = compx17::CMD_CONNECT;
        body[5] = 1;
        assert_eq!(compx17::parse_online(&body), Some(true));
        body[5] = 0;
        assert_eq!(compx17::parse_online(&body), Some(false));
    }

    // ---- Sinowealth 65B -----------------------------------------------

    /// 签名 `02 00 83` 放在 9/10/11；唤醒标志在签名前第 5 字节（下标 6）。
    fn sino_reply(awake: u8, charging: u8, pct: u8) -> [u8; 65] {
        let mut f = [0u8; 65];
        f[6] = awake;
        f[9] = 0x02;
        f[10] = 0x00;
        f[11] = 0x83;
        f[12] = charging;
        f[13] = pct;
        f
    }

    #[test]
    fn sinowealth_parses_level_and_charging() {
        match sinowealth::parse(&sino_reply(sinowealth::AWAKE_A1, 0, 94)) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(94));
                assert!(!r.charging);
            }
            other => panic!("应当读出 94%，实际 {other:?}"),
        }
    }

    #[test]
    fn sinowealth_charging_bit() {
        match sinowealth::parse(&sino_reply(sinowealth::AWAKE_A1, 1, 55)) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(55));
                assert!(r.charging);
            }
            other => panic!("应当识别充电中，实际 {other:?}"),
        }
    }

    #[test]
    fn sinowealth_asleep_marker() {
        let raw = sino_reply(sinowealth::ASLEEP_A4, 0, 88);
        assert_eq!(sinowealth::parse(&raw), Reply::Asleep);
    }

    #[test]
    fn sinowealth_ignores_stray_0x83() {
        let mut raw = [0u8; 65];
        raw[20] = 0x83;
        raw[21] = 0x01;
        raw[22] = 0x42;
        assert_eq!(sinowealth::parse(&raw), Reply::Foreign);
    }

    #[test]
    fn sinowealth_rejects_out_of_range_percent() {
        assert_eq!(
            sinowealth::parse(&sino_reply(sinowealth::AWAKE_A1, 0, 200)),
            Reply::Foreign
        );
    }

    #[test]
    fn sinowealth_request_frame_layout() {
        let f = sinowealth::build(0x00, sinowealth::CMD_BATTERY);
        assert_eq!(f.len(), 65);
        assert_eq!(&f[..7], &[0x00, 0x00, 0x00, 0x02, 0x02, 0x00, 0x83]);
    }

    // ---- Nordic 64B ---------------------------------------------------

    #[test]
    fn nordic_checksum_roundtrip() {
        let f = nordic64::build(true);
        assert_eq!(f[0], nordic64::RID_WIRELESS);
        assert_eq!(f[2], nordic64::OP_BASE_INFO);
        assert_eq!(f[3], nordic64::SUB_POWER);
        assert_eq!(nordic64::checksum(&f), f[63]);
    }

    #[test]
    fn nordic_wired_uses_lower_report_id() {
        assert_eq!(nordic64::build(false)[0], nordic64::RID_WIRED);
    }

    #[test]
    fn nordic_legacy_layout() {
        let mut d = [0u8; 64];
        d[0] = 0x41;
        d[3] = nordic64::SUB_POWER;
        d[6] = 77;
        match nordic64::parse(&d) {
            Reply::Data(r) => assert_eq!(r.percent, Some(77)),
            other => panic!("老版布局应当读出 77%，实际 {other:?}"),
        }
    }

    #[test]
    fn nordic_v2_layout_by_tag() {
        let mut d = [0u8; 64];
        d[0] = 0x41;
        d[3] = nordic64::SUB_POWER;
        d[6] = 0x15;
        d[7] = 0x19;
        d[11] = 62;
        match nordic64::parse(&d) {
            Reply::Data(r) => assert_eq!(r.percent, Some(62)),
            other => panic!("新版布局应当读出 62%，实际 {other:?}"),
        }
    }

    #[test]
    fn nordic_tolerates_leading_zero() {
        let mut d = [0u8; 65];
        d[1] = 0x41;
        d[4] = nordic64::SUB_POWER;
        d[7] = 44;
        match nordic64::parse(&d) {
            Reply::Data(r) => assert_eq!(r.percent, Some(44)),
            other => panic!("应当剥掉前导 0x00，实际 {other:?}"),
        }
    }

    #[test]
    fn nordic_rejects_wrong_sub_command() {
        let mut d = [0u8; 64];
        d[0] = 0x41;
        d[3] = 0x02;
        assert_eq!(nordic64::parse(&d), Reply::Foreign);
    }

    // ---- weisheng（VGN S99）-------------------------------------------

    #[test]
    fn weisheng_rejects_wrong_command_echo() {
        let raw = [0x04, 0x00, 0x00, 0x1B, 0x06, 0x00, 0x00, 0x00, 0x4F];
        assert_eq!(weisheng::parse(&raw), Reply::Foreign);
    }

    #[test]
    fn weisheng_real_capture_decodes_to_79() {
        let raw = [0x04u8, 0x00, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x4F];
        match weisheng::parse(&raw) {
            Reply::Data(r) => assert_eq!(r.percent, Some(79)),
            other => panic!("应当读出 79%，实际 {other:?}"),
        }
    }

    #[test]
    fn weisheng_sleep_reply_is_asleep_not_255_percent() {
        let raw = [0x04u8, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(weisheng::parse(&raw), Reply::Asleep);
    }

    #[test]
    fn weisheng_accepts_both_stripped_and_prefixed() {
        let prefixed = [0x04u8, 0x00, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x32];
        let stripped = [0x00u8, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x32];
        match (weisheng::parse(&prefixed), weisheng::parse(&stripped)) {
            (Reply::Data(a), Reply::Data(b)) => assert_eq!(a.percent, b.percent),
            (a, b) => panic!("两种形态都应当解析成功，实际 {a:?} / {b:?}"),
        }
    }

    #[test]
    fn weisheng_command_echo_is_d2() {
        let a = [0x04, 0x00, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x32];
        let mut b = a;
        b[2] = 0xAA;
        assert_eq!(weisheng::parse(&a), weisheng::parse(&b));
        let mut c = a;
        c[3] = 0xAA;
        assert_eq!(weisheng::parse(&c), Reply::Foreign);
    }

    // ---- GameSir ------------------------------------------------------

    #[test]
    fn gamesir_verified_traffic_decodes() {
        let mut raw = [0u8; 64];
        raw[0] = gamesir::REPORT_ID_IN;
        raw[1] = 0x0E;
        raw[2] = gamesir::CMD_DEVICE_INFO;
        raw[3] = gamesir::SUB_BUILTIN;
        raw[13] = 93;
        match gamesir::parse(&raw) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(93));
                assert!(!r.charging);
            }
            other => panic!("应当读出 93%，实际 {other:?}"),
        }
    }

    #[test]
    fn gamesir_idle_noise_rejected() {
        for (cmd, sub) in [(0u8, 0u8), (0x0A, 0x02), (0x0B, 0x01)] {
            let mut raw = [0u8; 64];
            raw[0] = gamesir::REPORT_ID_IN;
            raw[2] = cmd;
            raw[3] = sub;
            raw[13] = 77;
            assert_eq!(
                gamesir::parse(&raw),
                Reply::Foreign,
                "cmd={cmd} sub={sub} 的噪声帧不该被解析"
            );
        }
    }

    #[test]
    fn gamesir_charging_sentinel() {
        let mut raw = [0u8; 32];
        raw[0] = gamesir::REPORT_ID_IN;
        raw[2] = gamesir::CMD_DEVICE_INFO;
        raw[3] = gamesir::SUB_BUILTIN;
        raw[13] = gamesir::CHARGING_SENTINEL;
        match gamesir::parse(&raw) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(100));
                assert!(r.charging);
            }
            other => panic!("应当识别为充电中，实际 {other:?}"),
        }
    }

    #[test]
    fn gamesir_request_frame_layout() {
        let f = gamesir::build();
        assert_eq!(f.len(), 32);
        assert_eq!(&f[..4], &[0x07, 3, 0x0A, 0x01]);
        assert!(f[4..].iter().all(|b| *b == 0));
    }

    // ---- 三态语义 ------------------------------------------------------

    #[test]
    fn only_data_converts_to_reading() {
        assert!(Reply::Data(Reading::new(50)).into_reading().is_some());
        assert!(Reply::Asleep.into_reading().is_none());
        assert!(Reply::Foreign.into_reading().is_none());
    }
}
