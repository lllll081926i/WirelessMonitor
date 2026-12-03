//! Xbox 手柄电量兜底（XInput）。
//!
//! XInput 不给真实百分比，只给四档：空 / 低 / 中 / 满。
//! 这里按老项目的经验映射成 5 / 25 / 60 / 100，并在提示里标明是粗档。
//!
//! 覆盖范围：Xbox 无线适配器、USB 线、蓝牙连着的手柄（只要系统把它算作
//! XInput 设备），以及插在手柄上的耳机（XInput 单独有一路电量）。

use windows_sys::Win32::UI::Input::XboxController::{
    XInputGetBatteryInformation, XInputGetState, BATTERY_DEVTYPE_GAMEPAD, BATTERY_DEVTYPE_HEADSET,
    BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_LOW, BATTERY_LEVEL_MEDIUM, BATTERY_TYPE_ALKALINE,
    BATTERY_TYPE_NIMH, XINPUT_BATTERY_INFORMATION, XINPUT_STATE,
};

use crate::fallback::{Fallback, Taken, XBOX_ID};
use crate::plugin::{BatteryPlugin, DeviceState, Kind, Link, Reading};

pub struct XboxControllers;

impl Fallback for XboxControllers {
    fn id(&self) -> &'static str {
        XBOX_ID
    }

    fn poll(&self, taken: &Taken, _plugins: &[Box<dyn BatteryPlugin>]) -> Vec<DeviceState> {
        let mut out = Vec::new();
        // 蓝牙那一层可能已经报了同一台 Xbox（名字里带 Xbox），别重复
        if taken.any_name_contains("xbox") {
            return out;
        }

        for user in 0..4u32 {
            let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
            // 空槽位也会应答电池查询（适配器会报出四个「中」），所以先确认有手柄
            if unsafe { XInputGetState(user, &mut state) } != 0 {
                continue;
            }

            let mut battery: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
            if unsafe { XInputGetBatteryInformation(user, BATTERY_DEVTYPE_GAMEPAD, &mut battery) } == 0
            {
                if let Some(percent) = percent_of(battery.BatteryType, battery.BatteryLevel) {
                    out.push(DeviceState {
                        plugin_id: XBOX_ID.to_string(),
                        name: format!("Xbox 控制器 {}", user + 1),
                        kind: Kind::Gamepad,
                        link: Link::Receiver24G,
                        reading: Some(Reading::new(percent).note("XInput 粗档")),
                    });
                }
            }

            let mut headset: XINPUT_BATTERY_INFORMATION = unsafe { std::mem::zeroed() };
            if unsafe { XInputGetBatteryInformation(user, BATTERY_DEVTYPE_HEADSET, &mut headset) } == 0
            {
                if let Some(percent) = percent_of(headset.BatteryType, headset.BatteryLevel) {
                    out.push(DeviceState {
                        plugin_id: XBOX_ID.to_string(),
                        name: format!("Xbox 耳机 {}", user + 1),
                        kind: Kind::Headset,
                        link: Link::Receiver24G,
                        reading: Some(Reading::new(percent).note("XInput 粗档")),
                    });
                }
            }
        }
        out
    }
}

/// 只认碱性 / 镍氢电池；有线、未连接、未知类型都当作没有电量。
fn percent_of(battery_type: u8, level: u8) -> Option<u8> {
    if battery_type != BATTERY_TYPE_ALKALINE && battery_type != BATTERY_TYPE_NIMH {
        return None;
    }
    Some(match level {
        BATTERY_LEVEL_EMPTY => 5,
        BATTERY_LEVEL_LOW => 25,
        BATTERY_LEVEL_MEDIUM => 60,
        _ => 100,
    })
}
