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
//!    本插件把 `raw[3] == 0xFF` 判为休眠/无应答，绝不当成数据返回。

use std::time::{Duration, Instant};

use crate::hid::{self, HidCollection};
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};

const VID: u16 = 0x320F;
const PID_DONGLE: u16 = 0x5088;
const PID_WIRED: u16 = 0x5055;

/// 只有这个集合能收发厂商命令。
const USAGE_PAGE: u16 = 0xFF1C;
const USAGE: u16 = 146;

const REPORT_ID: u8 = 4;
const CMD_GET_BATTERY: u8 = 26;

/// 固件/dongle 的「命令失败」码：休眠时所有命令都回这个值。
const STATUS_FAIL: u8 = 0xFF;

pub struct VgnS99;

impl VgnS99 {
    pub const ID: &'static str = "vgn-weisheng";

    fn channel(collections: &[HidCollection]) -> Option<&HidCollection> {
        collections
            .iter()
            .find(|c| c.usage_page == USAGE_PAGE && c.usage == USAGE)
    }
}

/// 解析输入报告：`raw` 可能含 report id，也可能不含（取决于平台）。
///
/// 返回 `(命令回显, 电量)`。
fn parse_input(raw: &[u8]) -> Option<(u8, u8)> {
    if raw.is_empty() {
        return None;
    }
    // hidapi 语义：首字节是 report id 时整体右移一位
    let d = if raw[0] == REPORT_ID { &raw[1..] } else { raw };
    if d.len() <= 7 {
        return None;
    }
    let cmd = d[2];
    if cmd != CMD_GET_BATTERY {
        return None;
    }
    if d[3] == STATUS_FAIL {
        // 休眠或固件拒绝执行：不是电量数据
        return Some((cmd, STATUS_FAIL));
    }
    Some((cmd, d[7]))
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
        if collections
            .iter()
            .any(|c| c.vid == VID && c.pid == PID_WIRED)
        {
            Link::Wired
        } else {
            Link::Receiver24G
        }
    }

    /// 这个家族的电量帧**没有充电位字段**（docs/04、docs/15 均明确记录，
    /// `raw[9]` 恒为 0），所以只能按连接方式判断：
    /// 插着 USB-C 数据线（有线通道 320F:5055）时就是在充电。
    fn charging(&self, collections: &[HidCollection]) -> Option<bool> {
        let wired = collections
            .iter()
            .any(|c| c.vid == VID && c.pid == PID_WIRED);
        let dongle = collections
            .iter()
            .any(|c| c.vid == VID && c.pid == PID_DONGLE);
        if wired {
            Some(true)
        } else if dongle {
            Some(false)
        } else {
            None
        }
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        // 有线通道优先，避免无线丢包
        let picked = probe
            .collections
            .iter()
            .filter(|c| c.usage_page == USAGE_PAGE && c.usage == USAGE)
            .min_by_key(|c| if c.pid == PID_WIRED { 0 } else { 1 })
            .or_else(|| VgnS99::channel(probe.collections))?;

        let dev = hid::HidDev::open(picked)?;
        dev.flush();

        // 输出报表：report id 4 + 7 字节命令帧 `00 00 1A 06 00 00 00`
        let frame = [REPORT_ID, 0, 0, CMD_GET_BATTERY, 6, 0, 0, 0];

        // dongle 空闲一段时间后第一条命令经常丢掉（实测：同一条命令
        // 第一次无应答、第二次就正常回电平），所以这里重试几次，
        // 不要因为一次超时就把设备标成“未读取”。
        // 只发一次，不自动重试：读不到就交给「用户一动就重读」的逻辑
        // （见 input_watch.rs）—— 自动重试既唤不醒休眠设备，也拖慢轮询。
        dev.flush();
        if !dev.write(&frame, 200) {
            return Some(Reading::default().online(Some(false)));
        }
        let deadline = Instant::now() + Duration::from_millis(500);
        while Instant::now() < deadline {
            let remain = deadline.saturating_duration_since(Instant::now());
            let ms = remain.as_millis().max(1) as u32;
            match dev.read(ms) {
                Some(raw) => {
                    if let Some((_cmd, level)) = parse_input(&raw) {
                        if level == STATUS_FAIL {
                            // 休眠时固件回 0xFF，再重发也是这个结果
                            return Some(
                                Reading::default()
                                    .online(Some(false))
                                    .note("键盘休眠中，按任意键后自动重读"),
                            );
                        }
                        return Some(Reading::new(level));
                    }
                }
                None => break,
            }
        }
        Some(Reading::default().online(Some(false)))
    }

    /// `--raw`：只发一条取电量命令，把原始应答帧打印出来。
    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        let picked = probe
            .collections
            .iter()
            .filter(|c| c.usage_page == USAGE_PAGE && c.usage == USAGE)
            .min_by_key(|c| if c.pid == PID_WIRED { 0 } else { 1 })
            .or_else(|| VgnS99::channel(probe.collections))?;
        let dev = hid::HidDev::open(picked)?;
        dev.flush();
        let frame = [REPORT_ID, 0, 0, CMD_GET_BATTERY, 6, 0, 0, 0];
        dev.write(&frame, 200);
        dev.read(600)
    }
}
