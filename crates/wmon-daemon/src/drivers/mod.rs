//! 扩展通用驱动与协议族子系统（纯 Rust，零外部子进程）：
//! - `flagship`：罗技 HID++ 1.0/2.0、雷蛇 90B Feature、索尼 DS4/DualSense、海盗船 Void/Bragi、
//!   赛睿 Arctis/Nova/Aerox、HyperX Cloud/Haste2/Dart、Xbox WinRT WGI 真实 1% 电量；
//! - `families`：国产/客制化公模协议族（ATK BitMouse/Holtek、星闪 NearLink/ICARUS、BLK/Airoha 耳机、
//!   雷柏 VT 被动监听、Semico/SONiX/MCHOSE G3/Raigor、飞智/北通/八位堂手柄）+ 严格 HID 布局安全自动识别；
//! - `bt_audio`：蓝牙音频多仓（Nothing/CMF、Sony WH/WF、Samsung Galaxy Buds、Anker Soundcore RFCOMM）。

pub mod bt_audio;
pub mod families;
pub mod flagship;

use std::collections::BTreeSet;

use crate::discovery::PolledDevice;
use crate::hid::HidCollection;

/// 在每轮全量/活跃探测中执行全部内置大厂通用驱动（先于标准 HID 兜底），
/// 并返回已被认领的 `(vid, pid)` 集合以避免重复显示。
pub fn poll_flagship(
    collections: &[HidCollection],
    claimed_vp: &mut BTreeSet<(u16, u16)>,
) -> Vec<PolledDevice> {
    let mut out = Vec::new();
    flagship::poll_logitech(collections, claimed_vp, &mut out);
    flagship::poll_razer(collections, claimed_vp, &mut out);
    flagship::poll_playstation(collections, claimed_vp, &mut out);
    flagship::poll_corsair(collections, claimed_vp, &mut out);
    flagship::poll_steelseries(collections, claimed_vp, &mut out);
    flagship::poll_hyperx(collections, claimed_vp, &mut out);
    families::poll_dedicated_chinese_gamepads(collections, claimed_vp, &mut out);
    families::poll_rapoo_passive(collections, claimed_vp, &mut out);
    out
}
