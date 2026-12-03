//! 标准 HID 电量兜底。
//!
//! 很多设备根本没走厂商私有协议，而是按 HID 规范把自己的电量放在标准位置：
//! `0x06:0x20`（Battery Strength）、`0x85:0x65`（Absolute State Of Charge）、
//! `0x85:0x66`（Remaining Capacity）。Windows 的 hidclass 和 Linux 的 hid-input
//! 都认这几处，所以不需要知道设备型号。
//!
//! 只在「厂商插件没认领」且「蓝牙兜底没报过」的集合上尝试，
//! 键鼠的顶层集合（usage page 0x01）直接跳过：它们被系统独占，
//! 而且电量字段在别的集合里也能读到。

use crate::devices;
use crate::fallback::{Fallback, Taken, HID_ID};
use crate::hid::{self, HidCollection};
use crate::plugin::{BatteryPlugin, DeviceState, Kind, Link, Reading};

pub struct StandardHid;

impl Fallback for StandardHid {
    fn id(&self) -> &'static str {
        HID_ID
    }

    fn poll(&self, taken: &Taken, plugins: &[Box<dyn BatteryPlugin>]) -> Vec<DeviceState> {
        let mut out = Vec::new();
        for ((vid, pid), members) in devices::group(hid::enumerate()) {
            if plugins.iter().any(|p| p.matches(&members)) {
                continue;
            }
            let name = members
                .iter()
                .map(hid::product_string)
                .find(|s| !s.is_empty())
                .unwrap_or_else(|| "无线设备".to_string());
            // 蓝牙兜底已经按同样的名字报过了（同一副耳机常见）
            if taken.has_name(&name) {
                continue;
            }
            let _ = (vid, pid);

            let mut percent = None;
            for c in &members {
                if !can_carry_battery(c) {
                    continue;
                }
                if let Some(pct) = hid::standard_battery(c) {
                    percent = Some(pct);
                    break;
                }
            }
            let Some(percent) = percent else { continue };

            let mut kind = kind_from_collections(&members);
            if kind == Kind::Other {
                kind = crate::tray::guess_kind(&name);
            }
            out.push(DeviceState {
                plugin_id: HID_ID.to_string(),
                name,
                kind,
                link: Link::Hid,
                reading: Some(Reading::new(percent)),
            });
        }
        out
    }
}

/// 值得去读一读的集合。
///
/// * `usage page 0x01`：键鼠手柄的顶层集合，系统独占打开，跳过；
/// * `0x84 / 0x85`：UPS、电源设备，不是我们要的外设；
/// * 没有任何报表长度的集合读不出东西。
fn can_carry_battery(c: &HidCollection) -> bool {
    if c.usage_page == 0x01 || c.usage_page == 0x84 || c.usage_page == 0x85 {
        return false;
    }
    c.feat_len > 0 || c.in_len > 0
}

/// 从集合的 usage 判断设备类别（比猜名字可靠）。
fn kind_from_collections(collections: &[HidCollection]) -> Kind {
    let mut mouse = false;
    let mut keyboard = false;
    let mut gamepad = false;
    for c in collections {
        if c.usage_page != 0x01 {
            continue;
        }
        match c.usage {
            0x02 => mouse = true,
            0x04 | 0x05 => gamepad = true,
            0x06 => keyboard = true,
            _ => {}
        }
    }
    if mouse {
        Kind::Mouse
    } else if gamepad {
        Kind::Gamepad
    } else if keyboard {
        Kind::Keyboard
    } else {
        Kind::Other
    }
}
