//! 通用兜底来源：不依赖任何厂商私有协议。
//!
//! 和 `plugins` 的分工：
//! * 插件按 HID 集合认领具体型号（达尔优、VGN、GameSir……），负责厂商协议；
//! * 兜底来源自己枚举系统，把「协议没研究过、但系统本来就知道电量」的设备补上。
//!
//! 目前两层：
//! * 蓝牙 Battery Service —— Windows 自己从 GATT `0x180F`（BLE）或
//!   HFP 电量指示（经典蓝牙）读到的值，存在设备属性里；
//! * HID 标准电量字段 —— `0x06:0x20` / `0x85:0x65` / `0x85:0x66`，
//!   协议里定义好位置的百分比，部分键盘、鼠标、手柄直接按规范上报。

use crate::plugin::{BatteryPlugin, DeviceState};

/// 蓝牙兜底的固定 id，同时作为本地缓存里的插件键。
pub const BT_ID: &str = "bt-battery";
/// 标准 HID 兜底的固定 id。
pub const HID_ID: &str = "hid-battery";
/// Xbox 手柄兜底的固定 id。
pub const XBOX_ID: &str = "xbox";

pub fn is_fallback(id: &str) -> bool {
    id == BT_ID || id == HID_ID || id == XBOX_ID
}

/// 本次轮询里已经报过的设备名，兜底不再重复上报同一台。
///
/// 同一副耳机常常既暴露 HID 音量集合、又有蓝牙电量属性；
/// 两边都报就会在任务栏上出现两条一模一样的条目。
#[derive(Default)]
pub struct Taken {
    names: Vec<String>,
}

impl Taken {
    pub fn from_states(states: &[DeviceState]) -> Self {
        Taken {
            names: states.iter().map(|s| s.name.clone()).collect(),
        }
    }

    pub fn push(&mut self, name: &str) {
        self.names.push(name.to_string());
    }

    /// 名字里是否已经出现过某个词（比如蓝牙层已经报过一台 Xbox）。
    pub fn any_name_contains(&self, needle: &str) -> bool {
        self.names
            .iter()
            .any(|n| n.to_lowercase().contains(needle))
    }

    pub fn has_name(&self, name: &str) -> bool {
        let probe = name.trim().to_lowercase();
        self.names
            .iter()
            .any(|n| n.trim().to_lowercase() == probe)
    }
}

/// 一个兜底来源。
pub trait Fallback: Sync {
    fn id(&self) -> &'static str;

    /// 只读查询一次，返回本次新发现的设备。
    ///
    /// `taken` 是已经报过的设备，`plugins` 用来判断某个 HID 集合是否
    /// 已经被厂商插件认领（认领过的不要再走标准字段读一遍）。
    fn poll(&self, taken: &Taken, plugins: &[Box<dyn BatteryPlugin>]) -> Vec<DeviceState>;
}

pub fn all() -> Vec<Box<dyn Fallback>> {
    vec![
        Box::new(crate::bt::BluetoothDevices),
        Box::new(crate::hid_battery::StandardHid),
        Box::new(crate::xbox::XboxControllers),
    ]
}
