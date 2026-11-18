//! 插件模板：复制这个文件来加一台新设备。
//!
//! 步骤：
//! 1. 复制为 `src/plugins/<你的设备>.rs`，把所有 `Template` 换成你的名字；
//! 2. 填 `VID` / `PID` / `USAGE_PAGE` / `USAGE` 与帧常量；
//! 3. 实现 `matches` 与 `poll`；
//! 4. 在 `src/plugins/mod.rs` 的 `all()` 里加一行。
//!
//! **删掉这个文件不会影响编译**，它没有在 `mod.rs` 里注册。

#![allow(dead_code)]

use std::time::{Duration, Instant};

use crate::hid::{self, HidCollection};
use crate::plugin::{BatteryPlugin, Kind, Link, Probe, Reading};

// ---------------------------------------------------------------------------
// 1. 设备身份
// ---------------------------------------------------------------------------

const VID: u16 = 0x0000;
const PID: u16 = 0x0000;

/// 能收发厂商命令的那个 HID 集合。
///
/// 同一个设备通常暴露 5~8 个集合，必须按 usage_page + usage 精确匹配。
const USAGE_PAGE: u16 = 0xFF00;
const USAGE: u16 = 0x0001;

const REPORT_ID: u8 = 0x00;
/// 查询电量的命令字节。
const CMD_BATTERY: u8 = 0x00;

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
}

// ---------------------------------------------------------------------------
// 2. 帧编解码
// ---------------------------------------------------------------------------

/// 解析应答，返回电量百分比。
///
/// **必须只认自己的应答帧**：很多设备的输入端点空闲时会持续推送噪声帧，
/// 只比对 report id 会把垃圾数据当成电量。
fn parse_reply(raw: &[u8]) -> Option<u8> {
    if raw.len() < 8 {
        return None;
    }
    // TODO: 改成你自己的判据（report id / 命令回显 / 长度）
    if raw[0] != REPORT_ID || raw[1] != CMD_BATTERY {
        return None;
    }
    Some(raw[7].min(100))
}

// ---------------------------------------------------------------------------
// 3. 插件实现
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
            c.vid == VID && c.pid == PID && c.usage_page == USAGE_PAGE && c.usage == USAGE
        })
    }

    fn poll(&self, probe: &Probe<'_>) -> Option<Reading> {
        let coll = Template::channel(probe.collections)?;

        // 自己开、自己关。HidDev 的 Drop 会关闭句柄，不要缓存连接。
        let dev = hid::HidDev::open(coll)?;
        dev.flush();

        // 定长栈上缓冲，避免每次查询都分配堆内存。
        let mut frame = [0u8; 8];
        frame[0] = REPORT_ID;
        frame[1] = CMD_BATTERY;
        if !dev.write(&frame, 200) {
            // 写不进去通常意味着设备已经下线
            return None;
        }

        let deadline = Instant::now() + Duration::from_millis(500);
        while Instant::now() < deadline {
            let remain = deadline.saturating_duration_since(Instant::now());
            let ms = remain.as_millis().max(1) as u32;
            match dev.read(ms) {
                Some(raw) => {
                    if let Some(percent) = parse_reply(&raw) {
                        return Some(Reading::new(percent));
                    }
                    // 不是自己的应答帧，继续等
                }
                None => break,
            }
        }

        // 超时：设备可能在休眠。返回带说明的 unread，界面会保留上次读数。
        Some(Reading::unread("设备休眠，按一下键后自动重读"))
    }

    fn link(&self, _collections: &[HidCollection]) -> Link {
        Link::Receiver24G
    }

    /// 协议里没有充电位时才需要实现这个。
    ///
    /// 例如键盘可以按「有线通道 / 无线通道」推断，读不到就返回 None。
    fn charging(&self, _collections: &[HidCollection]) -> Option<bool> {
        None
    }

    /// 排错用：返回一条原始应答，供 `WirelessMonitor.exe --raw` 打印。
    fn debug_raw(&self, probe: &Probe<'_>) -> Option<Vec<u8>> {
        let coll = Template::channel(probe.collections)?;
        let dev = hid::HidDev::open(coll)?;
        dev.flush();
        let mut frame = [0u8; 8];
        frame[0] = REPORT_ID;
        frame[1] = CMD_BATTERY;
        dev.write(&frame, 200);
        dev.read(500)
    }
}
