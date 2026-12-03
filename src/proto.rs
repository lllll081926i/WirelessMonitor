//! 纯协议层：只做**帧构造**与**应答解析**，不含任何 Win32 调用。
//!
//! # 为什么要单独拆出来
//!
//! 原先三台设备的帧格式与解析都埋在各自的 `poll()` 里，`poll()` 一开句柄就没法测。
//! 拆开之后：
//!
//! * 解析逻辑可以拿真机抓到的报文直接回放验证（见 `tests/protocol.rs`）；
//! * 交互流程（打开通道、下发、等应答、丢弃噪声帧）收敛到
//!   [`crate::probe`] 的通用运行器，加设备只写"怎么拼帧、怎么读字节"；
//! * 同一类帧格式可以被多个型号复用。
//!
//! # 三态应答
//!
//! 解析结果不是 `Option<电量>`，而是 [`Reply`]：
//!
//! * [`Reply::Data`] —— 读到了有效电量；
//! * [`Reply::Asleep`] —— 设备明确回了“我现在休眠”（不是本帧的应答，不能当数据）；
//! * [`Reply::Foreign`] —— 不是本协议的应答，继续等下一帧。
//!
//! 休眠必须与噪音分开：把休眠帧当成电量会显示 0% 或 255%，
//! 而把它当成噪音则会一直等到超时、白白拖慢轮询。

use crate::plugin::Reading;

/// 一次应答解析的结果。
///
/// 三态而不是 `Option<电量>`，因为“读不到”有两种需要区分的含义：
/// 设备明确睡了（保留旧读数并标注），还是根本不是本协议的帧（继续等）。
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
// 达尔优 A950 / A955（Compx 17 字节 Feature 帧）
// ---------------------------------------------------------------------------

/// Compx 17 字节帧：`[report_id, ...body 14 字节..., checksum]`。
///
/// 校验式（两个方向同式）：`chk = (0x55 - sum(frame[0..15])) & 0xFF`。
pub mod compx17 {
    use super::Reply;
    use crate::plugin::Reading;

    pub const REPORT_LEN: usize = 17;
    pub const CHECK_BASE: u8 = 0x55;
    /// 电量命令。
    pub const CMD_BATTERY: u8 = 0x04;
    /// 连接状态命令。
    pub const CMD_CONNECT: u8 = 0x03;
    /// 应答里「状态」字节非 0 表示命令被拒绝。
    pub const STATUS_OK: u8 = 0x00;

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
    ///
    /// body 布局：`[cmd, status, 0, 0, 0, percent, charging, ...]`。
    pub fn parse_battery(body: &[u8]) -> Reply {
        if body.len() < 7 || body[0] != CMD_BATTERY {
            return Reply::Foreign;
        }
        if body[1] != STATUS_OK {
            // 状态位非 0：命令被拒（多半是休眠），不是电量
            return Reply::Asleep;
        }
        let percent = body[5].min(100);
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
    /// **`d[1]` 恒为 0x00，不能当命令判据** —— 这是踩过的坑
    /// （原代码注释里写作 `raw[2]`，含 report id 时的下标）。
    ///
    /// 休眠时固件把命令回显位写成 0xFF（`04 00 00 FF …`），
    /// 与“配置被写坏”同形，必须判为休眠而不是当作某种电量。
    pub fn parse(raw: &[u8]) -> Reply {
        if raw.is_empty() {
            return Reply::Foreign;
        }
        // 首字节是 report id 时整体右移一位
        let d = if raw[0] == REPORT_ID { &raw[1..] } else { raw };
        if d.len() <= 7 {
            return Reply::Foreign;
        }
        // 休眠优先判：否则 0xFF 会落到后面的命令不匹配分支，丢失“设备还活着但睡了”这个信息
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
    ///
    /// 三个必踩的坑（写错一律 `err=87`）：report id 是 0x07 不是 0x00；
    /// 帧头顺序是 `[len][cmd][sub]`；写入长度必须正好 32 字节。
    pub fn build() -> [u8; REPORT_LEN] {
        let mut buf = [0u8; REPORT_LEN];
        buf[0] = REPORT_ID_OUT;
        buf[1] = 3;
        buf[2] = CMD_DEVICE_INFO;
        buf[3] = SUB_BUILTIN;
        buf
    }

    /// 解析应答。
    ///
    /// 该端点空闲时每秒推约 290 帧 `06 00 00 …`，因此必须三条一起筛：
    /// report id + cmd + sub，只比 report id 会把噪声当数据。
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
        // 只有 report id 0x08 时：0x55 - 0x08 = 0x4D
        let f = compx17::build(0x08, &[]);
        assert_eq!(f[16], 0x4D);
        assert_eq!(compx17::checksum(&f), f[16]);
    }

    #[test]
    fn compx_roundtrip_rejects_corrupted_frame() {
        let mut f = compx17::build(0x09, &[compx17::CMD_BATTERY]);
        assert!(compx17::parse_frame(&f, 0x09).is_some());
        // 改一个字节，校验必须失败
        f[5] ^= 0xFF;
        assert!(compx17::parse_frame(&f, 0x09).is_none());
        // 只坏校验位也必须拒
        let mut g = compx17::build(0x09, &[compx17::CMD_BATTERY]);
        g[16] ^= 0x01;
        assert!(compx17::parse_frame(&g, 0x09).is_none());
    }

    /// `ex/dareu_a950_re/evidence/readonly-probe.log` 的真机报文：
    /// `09 04 00 00 00 02 64 00 00 … E2` → 电量 0x64 = 100%，未充电。
    #[test]
    fn compx_real_capture_decodes_to_full() {
        let mut frame = [0u8; compx17::REPORT_LEN];
        frame[0] = 0x09;
        frame[1] = compx17::CMD_BATTERY;
        frame[6] = 0x64;
        frame[16] = compx17::checksum(&frame);

        let body = compx17::parse_frame(&frame, 0x09).expect("校验应当通过");
        match compx17::parse_battery(&body) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(100));
                assert!(!r.charging);
            }
            other => panic!("应当读出 100%，实际 {other:?}"),
        }
    }

    #[test]
    fn compx_charging_bit() {
        let mut frame = [0u8; compx17::REPORT_LEN];
        frame[0] = 0x09;
        frame[1] = compx17::CMD_BATTERY;
        frame[6] = 50;
        frame[7] = 1;
        frame[16] = compx17::checksum(&frame);
        let body = compx17::parse_frame(&frame, 0x09).unwrap();
        match compx17::parse_battery(&body) {
            Reply::Data(r) => {
                assert_eq!(r.percent, Some(50));
                assert!(r.charging);
            }
            other => panic!("应当识别充电中，实际 {other:?}"),
        }
    }

    /// 状态位非 0 = 命令被拒，绝不能当成电量。
    #[test]
    fn compx_nonzero_status_is_asleep_not_data() {
        let body = [0x04, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(compx17::parse_battery(&body), Reply::Asleep);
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

    // ---- weisheng（VGN S99）-------------------------------------------

    #[test]
    fn weisheng_rejects_wrong_command_echo() {
        // 剥壳后 d[2] 是命令回显；这里故意给 0x1B 而不是 26
        let raw = [0x04, 0x00, 0x00, 0x1B, 0x06, 0x00, 0x00, 0x00, 0x4F];
        assert_eq!(weisheng::parse(&raw), Reply::Foreign);
    }

    /// `ex/vgn/docs/15_实测复盘` 的真机应答 → 79%。
    #[test]
    fn weisheng_real_capture_decodes_to_79() {
        let raw = [0x04u8, 0x00, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x4F];
        match weisheng::parse(&raw) {
            Reply::Data(r) => assert_eq!(r.percent, Some(79)),
            other => panic!("应当读出 79%，实际 {other:?}"),
        }
    }

    /// 休眠应答 `04 00 00 FF …` 与「配置写坏」同形，必须判为休眠。
    #[test]
    fn weisheng_sleep_reply_is_asleep_not_255_percent() {
        let raw = [0x04u8, 0x00, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(weisheng::parse(&raw), Reply::Asleep);
    }

    /// 平台可能剥掉 report id，两种形态都要认。
    #[test]
    fn weisheng_accepts_both_stripped_and_prefixed() {
        // 含 report id：04 00 00 1A 06 00 00 00 32
        let prefixed = [0x04u8, 0x00, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x32];
        // 剥掉 report id 后的同样帧
        let stripped = [0x00u8, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x32];
        match (weisheng::parse(&prefixed), weisheng::parse(&stripped)) {
            (Reply::Data(a), Reply::Data(b)) => assert_eq!(a.percent, b.percent),
            (a, b) => panic!("两种形态都应当解析成功，实际 {a:?} / {b:?}"),
        }
    }

    /// 关键回归：`d[2]` 是命令回显，不能像原注释那样误认为 `d[1]` 是判据。
    #[test]
    fn weisheng_command_echo_is_d2() {
        let a = [0x04, 0x00, 0x00, 0x1A, 0x06, 0x00, 0x00, 0x00, 0x32];
        // 改 d[1]（固定字段）不影响判定
        let mut b = a;
        b[2] = 0xAA;
        assert_eq!(weisheng::parse(&a), weisheng::parse(&b));
        // 改 d[2]（命令回显）必须被拒
        let mut c = a;
        c[3] = 0xAA;
        assert_eq!(weisheng::parse(&c), Reply::Foreign);
    }

    // ---- GameSir 超新星 -------------------------------------------------

    /// `ex/GameSir_C3_Reverse/supernova/evidence/17_verified_traffic.md`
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

    /// 空闲时每秒约 290 帧 `06 00 00 …`，必须三条一起筛。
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

    /// 请求帧必须 32 字节且首四字节固定（写错一律 err=87）。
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
